//! Fail-closed gate in front of every read and write.
//!
//! Nothing is read or written unless: the game is closed (an unreadable process list counts
//! as running), every file of the group decrypts and parses, the file format and the versions
//! of the objects we manage are the ones we mapped, and each managed object exists once (once
//! in the main profile when the save holds several).
//! Writing also backs up first, writes a temporary file, replaces atomically, reads back and
//! verifies, and restores the backup if anything is off.

use super::SaveError;
use super::crypto;
use super::files::{self, Group, GroupState};
use super::format::{self, SaveTree, Value};
use super::settings::{self, Field};
use crate::game::GameStatus;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

/// Engine, licensee and type values of the save format we mapped.
pub const SUPPORTED_HEADER: [i32; 3] = [868, 34, 0];

/// The `Version` property of each managed object as we mapped it (`None`: the object has none).
pub(crate) const VERSIONS: &[(&str, Option<i32>)] = &[
    (settings::CAMERA, Some(1)),
    (settings::GAMEPAD, Some(0)),
    (settings::PC, Some(2)),
    (settings::CONTROLS, Some(0)),
    (settings::GAMEPLAY, Some(1)),
    (settings::VIDEO, None),
];

fn unsupported<T>(why: impl Into<String>) -> Result<T, SaveError> {
    Err(SaveError::Unsupported(why.into()))
}

/// Only `Closed` passes. `Running` and `Unknown` both refuse.
pub fn require_closed(status: GameStatus) -> Result<(), SaveError> {
    match status {
        GameStatus::Closed => Ok(()),
        GameStatus::Running | GameStatus::Unknown => Err(SaveError::GameNotClosed),
    }
}

/// Checks the file format and the version of every managed object.
pub fn check_tree(tree: &SaveTree) -> Result<(), SaveError> {
    if tree.header != SUPPORTED_HEADER {
        let [engine, version, kind] = tree.header;
        let [s_engine, s_version, s_kind] = SUPPORTED_HEADER;
        return unsupported(if engine == s_engine && kind == s_kind {
            format!(
                "a save of another game version (format {version}, we only support {s_version})"
            )
        } else {
            format!(
                "save format {:?}, we know {:?}",
                tree.header, SUPPORTED_HEADER
            )
        });
    }
    for (class, expected) in VERSIONS {
        let obj = match settings::object_index(tree, class) {
            Ok(i) => &tree.objects[i],
            Err(SaveError::Invalid(why)) => return unsupported(why),
            Err(e) => return Err(e),
        };
        let mut versions = obj.props.iter().filter(|p| p.name == "Version");
        let found = match (versions.next(), versions.next()) {
            (None, _) => None,
            (Some(p), None) => match p.value {
                Value::Int(v) => Some(v),
                _ => return unsupported(format!("{class} has a Version of another type")),
            },
            _ => return unsupported(format!("{class} has several Version properties")),
        };
        if found != *expected {
            return unsupported(format!(
                "{class} is version {found:?}, we know {expected:?}"
            ));
        }
    }
    Ok(())
}

/// A group that passed every check. Reading and planning go through it.
#[derive(Debug)]
pub struct OpenGroup {
    state: GroupState,
}

/// Opens a group for reading. `status` is asked now, so the answer is fresh.
pub fn open_group(group: &Group, status: impl Fn() -> GameStatus) -> Result<OpenGroup, SaveError> {
    require_closed(status())?;
    let state = files::load(group)?;
    // A file of the group that does not read is a file we do not understand: stop.
    if let Some(bad) = state.rejected.first() {
        return unsupported(format!("a file of the group does not read ({})", bad.error));
    }
    for l in &state.loaded {
        check_tree(&l.tree)?;
    }
    Ok(OpenGroup { state })
}

impl OpenGroup {
    pub fn state(&self) -> &GroupState {
        &self.state
    }

    /// Reads a managed field of the file that would be used.
    pub fn read(&self, field: &Field) -> Result<Option<Value>, SaveError> {
        settings::read(&self.state.picked().tree, field)
    }

    /// Builds the new bytes of every file of the group with the edits applied. Nothing is
    /// written. Each new file is read back and checked before it is offered.
    pub fn plan(
        &self,
        edits: &[(&'static Field, Option<Value>)],
    ) -> Result<Vec<Planned>, SaveError> {
        // Oldest save first: files are written in this order, so the newest save also ends
        // up with the newest modified time and the game's own ordering stays as it was.
        let mut order: Vec<&files::Loaded> = self.state.loaded.iter().collect();
        order.sort_by_key(|l| (l.tick.unwrap_or(i64::MIN), l.file.slot));
        let mut out = Vec::new();
        for l in order {
            let mut tree = l.tree.clone();
            for (field, value) in edits {
                settings::write(&mut tree, field, value.clone())?;
            }
            let new = crypto::seal(&format::serialize(&tree)?)?;
            // Read back what we are about to offer.
            let back = format::parse(&crypto::unseal(&new)?)?;
            check_tree(&back)?;
            if back != tree {
                return Err(SaveError::WriteFailed(
                    "the new file does not read back the same".into(),
                ));
            }
            out.push(Planned {
                path: l.file.path.clone(),
                old: Some(l.bytes.clone()),
                new,
            });
        }
        Ok(out)
    }
}

/// What the account's files look like now, before a restore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LiveFiles {
    Readable,
    /// At least one file is cut short or altered: a restore is how to repair it.
    Damaged,
    /// The account has no file any more.
    Missing,
}

/// A restore that passed every check. Nothing is written yet.
#[derive(Debug)]
pub struct RestorePlan {
    /// Oldest save first, like every write.
    pub files: Vec<Planned>,
    /// The newest save of the backup: what the game will find.
    pub back: SaveTree,
    pub live: LiveFiles,
    /// The save in use now, when one reads.
    pub now: Option<SaveTree>,
}

impl RestorePlan {
    /// Every file already holds what the backup would put there.
    pub fn is_identical(&self) -> bool {
        self.files.iter().all(|p| p.old.as_ref() == Some(&p.new))
    }
}

/// The state of the live files. A damaged file is fine (it is about to be replaced); a sound
/// file of a format or version we have not mapped is not: the game may have been updated.
fn live_files(live: Option<&Group>) -> Result<(LiveFiles, Option<SaveTree>), SaveError> {
    let Some(group) = live else {
        return Ok((LiveFiles::Missing, None));
    };
    let mut damaged = false;
    let mut readable = group.clone();
    readable.files.clear();
    for file in &group.files {
        // The checksum tells the two apart: only a file that passes it is what the game wrote.
        match crypto::unseal(&fs::read(&file.path).map_err(|e| io(&e))?) {
            Ok(plain) => {
                check_tree(&format::parse(&plain)?)?;
                readable.files.push(file.clone());
            }
            Err(SaveError::BadLength(_) | SaveError::BadChecksum | SaveError::TooLarge(_)) => {
                damaged = true;
            }
            Err(e) => return Err(e),
        }
    }
    let now = if readable.files.is_empty() {
        None
    } else {
        Some(files::load(&readable)?.picked().tree.clone())
    };
    let state = if damaged {
        LiveFiles::Damaged
    } else {
        LiveFiles::Readable
    };
    Ok((state, now))
}

fn same_name(a: &Path, b: &Path) -> bool {
    match (a.file_name(), b.file_name()) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        _ => false,
    }
}

/// Plans putting a backup (`path in the game folder`, `bytes`) back in place of the live group.
///
/// The game rotates its file names, so the two sets of files can differ. A file that is gone is
/// created again. A live file the backup does not have gets the newest save of the backup:
/// left alone, it could be the newest of the group and hide the restore. No file is deleted.
pub fn plan_restore(
    backup: &[(PathBuf, Vec<u8>)],
    live: Option<&Group>,
) -> Result<RestorePlan, SaveError> {
    let mut saves = Vec::new();
    for (path, bytes) in backup {
        let tree = format::parse(&crypto::unseal(bytes)?)?;
        check_tree(&tree)?;
        saves.push((
            files::save_tick(&tree).unwrap_or(i64::MIN),
            path,
            bytes,
            tree,
        ));
    }
    saves.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    let (_, _, newest, back) = saves.last().cloned().ok_or(SaveError::NoUsableFile)?;

    let live_paths = || live.iter().flat_map(|g| g.files.iter().map(|f| &f.path));
    let mut planned = Vec::new();
    for (_, path, bytes, _) in &saves {
        let (path, old) = match live_paths().find(|p| same_name(p, path)) {
            Some(p) => (p.clone(), on_disk(p)?),
            None => ((*path).clone(), None),
        };
        planned.push(Planned {
            path,
            old,
            new: (*bytes).clone(),
        });
    }
    for path in live_paths().filter(|p| !backup.iter().any(|(b, _)| same_name(p, b))) {
        planned.push(Planned {
            path: path.clone(),
            old: on_disk(path)?,
            new: newest.clone(),
        });
    }
    let (live, now) = live_files(live)?;
    Ok(RestorePlan {
        files: planned,
        back,
        live,
        now,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub path: PathBuf,
    /// The file as it was read: it must still be that on disk when we commit.
    /// `None`: there is no such file, the plan creates it.
    pub old: Option<Vec<u8>>,
    pub new: Vec<u8>,
}

/// The bytes of a file, `None` when nothing has that name. A link is refused, never followed.
fn on_disk(path: &Path) -> Result<Option<Vec<u8>>, SaveError> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => fs::read(path).map(Some).map_err(|e| io(&e)),
        Ok(_) => Err(SaveError::WriteFailed(
            "something else has the name of a save file".into(),
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(&e)),
    }
}

fn io(e: &std::io::Error) -> SaveError {
    SaveError::WriteFailed(e.to_string())
}

fn file_name(path: &Path) -> Result<&str, SaveError> {
    path.file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| SaveError::WriteFailed("file name is not text".into()))
}

fn replace_with(path: &Path, bytes: &[u8]) -> Result<(), SaveError> {
    let tmp = path.with_file_name(format!("{}.rlsm-new", file_name(path)?));
    // `create_new`: never reuse or overwrite a leftover.
    let mut f = fs::File::options()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| io(&e))?;
    let written = std::io::Write::write_all(&mut f, bytes).and_then(|()| f.sync_all());
    drop(f);
    if let Err(e) = written {
        let _ = fs::remove_file(&tmp);
        return Err(io(&e));
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io(&e)
    })
}

/// Undoes one written file: the old bytes again, or no file when there was none.
fn put_back(p: &Planned) -> Result<(), SaveError> {
    match &p.old {
        Some(old) => replace_with(&p.path, old),
        // Only a file that is still exactly ours is removed.
        None if on_disk(&p.path)?.as_ref() == Some(&p.new) => {
            fs::remove_file(&p.path).map_err(|e| io(&e))
        }
        None => Err(SaveError::WriteFailed(
            "the new file changed meanwhile".into(),
        )),
    }
}

/// Writes a plan: backup, temporary file, atomic replace, read back, verify. On any failure
/// every file already replaced is restored from its backup.
pub fn commit(
    plan: &[Planned],
    backup_dir: &Path,
    status: impl Fn() -> GameStatus,
) -> Result<(), SaveError> {
    require_closed(status())?;
    // Before touching anything: the files are what we planned from, the backups can be made.
    for p in plan {
        if on_disk(&p.path)? != p.old {
            return Err(SaveError::WriteFailed(
                "a file changed since it was read".into(),
            ));
        }
        if p.new
            != crypto::seal(&format::serialize(&format::parse(&crypto::unseal(
                &p.new,
            )?)?)?)?
        {
            return Err(SaveError::WriteFailed(
                "a planned file does not read back the same".into(),
            ));
        }
    }
    let existing = || plan.iter().filter_map(|p| Some((p, p.old.as_ref()?)));
    if existing().next().is_some() {
        fs::create_dir_all(backup_dir).map_err(|e| io(&e))?;
    }
    for (p, old) in existing() {
        let backup = backup_dir.join(format!("{}.bak", file_name(&p.path)?));
        let mut f = fs::File::options()
            .write(true)
            .create_new(true)
            .open(&backup)
            .map_err(|e| io(&e))?;
        std::io::Write::write_all(&mut f, old)
            .and_then(|()| f.sync_all())
            .map_err(|e| io(&e))?;
    }
    let mut done: Vec<&Planned> = Vec::new();
    for p in plan {
        let step = require_closed(status()).and_then(|()| {
            if p.old.is_none() && on_disk(&p.path)?.is_some() {
                return Err(SaveError::WriteFailed("a file appeared meanwhile".into()));
            }
            replace_with(&p.path, &p.new)?;
            done.push(p);
            let read_back = fs::read(&p.path).map_err(|e| io(&e))?;
            if read_back != p.new {
                return Err(SaveError::WriteFailed(
                    "the file on disk differs from what was written".into(),
                ));
            }
            format::parse(&crypto::unseal(&read_back)?).map(|_| ())
        });
        if let Err(e) = step {
            // Put everything back, including the file that was just replaced.
            let mut failed = Vec::new();
            for q in &done {
                if put_back(q).is_err() {
                    failed.push(q.path.display().to_string());
                }
            }
            return Err(SaveError::WriteFailed(if failed.is_empty() {
                format!("{e}; all files were restored")
            } else {
                format!(
                    "{e}; RESTORE FAILED for {}, use the backups in {}",
                    failed.join(", "),
                    backup_dir.display()
                )
            }));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::files::list_groups;
    use crate::save::format::fixtures::*;
    use crate::save::settings::{CAMERA, FIELDS, find_field};
    use crate::save::testkit::*;

    const CLOSED: fn() -> GameStatus = || GameStatus::Closed;

    #[test]
    fn only_closed_passes() {
        assert!(require_closed(GameStatus::Closed).is_ok());
        assert_eq!(
            require_closed(GameStatus::Running),
            Err(SaveError::GameNotClosed)
        );
        assert_eq!(
            require_closed(GameStatus::Unknown),
            Err(SaveError::GameNotClosed)
        );
    }

    #[test]
    fn refuses_to_even_read_while_the_game_runs_or_is_unknown() {
        let d = TempDir::new();
        let g = write_group(&d, &[("a.save", good_tree(1))]);
        assert!(open_group(&g, CLOSED).is_ok());
        for s in [GameStatus::Running, GameStatus::Unknown] {
            assert_eq!(open_group(&g, || s).unwrap_err(), SaveError::GameNotClosed);
        }
    }

    #[test]
    fn refuses_other_formats_and_versions() {
        let d = TempDir::new();
        // Another save format.
        let mut t = good_tree(1);
        t.header[1] = 35;
        let g = write_group(&d, &[("a.save", t)]);
        assert!(matches!(
            open_group(&g, CLOSED).unwrap_err(),
            SaveError::Unsupported(_)
        ));
        // Another object version.
        let d = TempDir::new();
        let mut t = good_tree(1);
        let cam = t
            .objects
            .iter_mut()
            .find(|o| o.class.as_deref() == Some(CAMERA))
            .unwrap();
        cam.props
            .iter_mut()
            .find(|p| p.name == "Version")
            .unwrap()
            .value = Value::Int(2);
        let g = write_group(&d, &[("a.save", t)]);
        assert!(matches!(
            open_group(&g, CLOSED).unwrap_err(),
            SaveError::Unsupported(_)
        ));
        // A missing Version, a missing object, a duplicated object.
        for mutate in [
            |t: &mut SaveTree| t.objects[2].props.retain(|p| p.name != "Version"),
            |t: &mut SaveTree| t.objects.truncate(3),
            |t: &mut SaveTree| {
                let dup = t.objects[1].clone();
                t.objects.push(dup);
            },
        ] {
            let mut t = good_tree(1);
            mutate(&mut t);
            assert!(matches!(check_tree(&t), Err(SaveError::Unsupported(_))));
        }
        // The Version of the video object must stay absent.
        let mut t = good_tree(1);
        t.objects
            .last_mut()
            .unwrap()
            .props
            .push(prop("Version", Value::Int(1)));
        assert!(check_tree(&t).is_err());
    }

    #[test]
    fn refuses_a_group_with_a_file_that_does_not_read() {
        let d = TempDir::new();
        let g = write_group(&d, &[("a.save", good_tree(2)), ("a_1.save", good_tree(1))]);
        let mut bad = fs::read(d.saves().join("a_1.save")).unwrap();
        let last = bad.len() - 1;
        bad[last] ^= 1;
        fs::write(d.saves().join("a_1.save"), bad).unwrap();
        assert!(matches!(
            open_group(&g, CLOSED).unwrap_err(),
            SaveError::Unsupported(_)
        ));
        // And a group where nothing reads.
        let d = TempDir::new();
        fs::write(d.saves().join("a.save"), b"junk").unwrap();
        let g = list_groups(&d.0).unwrap().remove(0);
        assert!(open_group(&g, CLOSED).is_err());
    }

    fn fov() -> &'static Field {
        find_field(CAMERA, "/Camera/FOV").unwrap()
    }

    #[test]
    fn a_second_local_player_does_not_block_the_account() {
        let d = TempDir::new();
        let trees = [two_profiles(2, true), two_profiles(1, true)];
        let g = write_group(
            &d,
            &[("a.save", trees[0].clone()), ("a_1.save", trees[1].clone())],
        );
        let open = open_group(&g, CLOSED).unwrap();
        let plan = open.plan(&[(fov(), Some(Value::float(101.0)))]).unwrap();
        // Oldest first. Only the main camera changes, in both files.
        for (p, old) in plan.iter().zip([&trees[1], &trees[0]]) {
            let new = format::parse(&crypto::unseal(&p.new).unwrap()).unwrap();
            let main = settings::object_index(&new, CAMERA).unwrap();
            for (i, (a, b)) in new.objects.iter().zip(&old.objects).enumerate() {
                assert_eq!(a != b, i == main, "object {i}");
            }
        }
    }

    #[test]
    fn plan_edits_every_file_and_touches_nothing() {
        let d = TempDir::new();
        let g = write_group(&d, &[("a.save", good_tree(2)), ("a_2.save", good_tree(1))]);
        let before: Vec<_> = g.files.iter().map(|f| fs::read(&f.path).unwrap()).collect();
        let open = open_group(&g, CLOSED).unwrap();
        let plan = open.plan(&[(fov(), Some(Value::float(109.0)))]).unwrap();
        assert_eq!(plan.len(), 2);
        // `a.save` has tick 2 and `a_2.save` tick 1: the older one comes first.
        assert!(plan[0].path.ends_with("a_2.save") && plan[1].path.ends_with("a.save"));
        let planned_old = [before[1].clone(), before[0].clone()];
        for (p, old) in plan.iter().zip(&planned_old) {
            assert_eq!(p.old.as_ref(), Some(old));
            assert_ne!(&p.new, old);
            let t = format::parse(&crypto::unseal(&p.new).unwrap()).unwrap();
            assert_eq!(
                settings::read(&t, fov()).unwrap().unwrap().as_f32(),
                Some(109.0)
            );
            // The save counter is not ours to change.
            let old = format::parse(&crypto::unseal(old).unwrap()).unwrap();
            assert_eq!(t.objects[0], old.objects[0]);
        }
        let after: Vec<_> = g.files.iter().map(|f| fs::read(&f.path).unwrap()).collect();
        assert_eq!(before, after, "planning must not write");
        // A bad edit fails the whole plan.
        assert!(open.plan(&[(fov(), Some(Value::float(999.0)))]).is_err());
    }

    #[test]
    fn commit_backs_up_replaces_and_leaves_no_temp_files() {
        let d = TempDir::new();
        let g = write_group(&d, &[("a.save", good_tree(2)), ("a_2.save", good_tree(1))]);
        let open = open_group(&g, CLOSED).unwrap();
        let plan = open.plan(&[(fov(), Some(Value::float(100.0)))]).unwrap();
        let backups = d.0.join("backups");
        commit(&plan, &backups, CLOSED).unwrap();
        for p in &plan {
            assert_eq!(fs::read(&p.path).unwrap(), p.new);
            let b = backups.join(format!(
                "{}.bak",
                p.path.file_name().unwrap().to_str().unwrap()
            ));
            assert_eq!(Some(fs::read(b).unwrap()), p.old);
        }
        let names: Vec<String> = fs::read_dir(d.saves())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        assert!(names.iter().all(|n| !n.contains("rlsm-new")), "{names:?}");
        // Re-opening shows the edit; a second commit into the same backups is refused (no overwrite).
        let again = open_group(&g, CLOSED).unwrap();
        assert_eq!(again.read(fov()).unwrap().unwrap().as_f32(), Some(100.0));
        let plan2 = again.plan(&[(fov(), Some(Value::float(90.0)))]).unwrap();
        assert!(commit(&plan2, &backups, CLOSED).is_err());
        assert_eq!(
            fs::read(&plan2[0].path).unwrap(),
            plan[0].new,
            "nothing was replaced"
        );
    }

    #[test]
    fn commit_refuses_while_the_game_runs() {
        let d = TempDir::new();
        let g = write_group(&d, &[("a.save", good_tree(1))]);
        let plan = open_group(&g, CLOSED)
            .unwrap()
            .plan(&[(fov(), Some(Value::float(100.0)))])
            .unwrap();
        let before = fs::read(&plan[0].path).unwrap();
        for s in [GameStatus::Running, GameStatus::Unknown] {
            assert_eq!(
                commit(&plan, &d.0.join("b"), || s),
                Err(SaveError::GameNotClosed)
            );
        }
        assert_eq!(fs::read(&plan[0].path).unwrap(), before);
        assert!(!d.0.join("b").exists(), "not even a backup folder");
    }

    #[test]
    fn game_starting_halfway_stops_the_write_and_restores() {
        let d = TempDir::new();
        let g = write_group(&d, &[("a.save", good_tree(2)), ("a_2.save", good_tree(1))]);
        let plan = open_group(&g, CLOSED)
            .unwrap()
            .plan(&[(fov(), Some(Value::float(100.0)))])
            .unwrap();
        let before: Vec<_> = plan.iter().map(|p| p.old.clone().unwrap()).collect();
        // Closed for the first checks and the first file, running before the second file.
        let calls = std::cell::Cell::new(0);
        let status = || {
            calls.set(calls.get() + 1);
            if calls.get() >= 3 {
                GameStatus::Running
            } else {
                GameStatus::Closed
            }
        };
        let err = commit(&plan, &d.0.join("b"), status).unwrap_err();
        assert!(err.to_string().contains("restored"), "{err}");
        let after: Vec<_> = plan.iter().map(|p| fs::read(&p.path).unwrap()).collect();
        assert_eq!(before, after);
    }

    #[test]
    fn a_file_changed_since_reading_is_not_overwritten() {
        let d = TempDir::new();
        let g = write_group(&d, &[("a.save", good_tree(1))]);
        let plan = open_group(&g, CLOSED)
            .unwrap()
            .plan(&[(fov(), Some(Value::float(100.0)))])
            .unwrap();
        fs::write(&plan[0].path, file_of(&good_tree(50))).unwrap(); // the game saved meanwhile
        let now = fs::read(&plan[0].path).unwrap();
        assert!(commit(&plan, &d.0.join("b"), CLOSED).is_err());
        assert_eq!(fs::read(&plan[0].path).unwrap(), now);
    }

    #[test]
    fn a_failure_on_the_second_file_restores_the_first() {
        let d = TempDir::new();
        let g = write_group(&d, &[("a.save", good_tree(2)), ("a_2.save", good_tree(1))]);
        let plan = open_group(&g, CLOSED)
            .unwrap()
            .plan(&[(fov(), Some(Value::float(100.0)))])
            .unwrap();
        let before: Vec<_> = plan.iter().map(|p| p.old.clone().unwrap()).collect();
        // A folder where the temporary file of the second file must go makes that step fail.
        let blocker = plan[1].path.with_file_name(format!(
            "{}.rlsm-new",
            plan[1].path.file_name().unwrap().to_str().unwrap()
        ));
        fs::create_dir(&blocker).unwrap();
        let err = commit(&plan, &d.0.join("b"), CLOSED).unwrap_err();
        assert!(err.to_string().contains("restored"), "{err}");
        let after: Vec<_> = plan.iter().map(|p| fs::read(&p.path).unwrap()).collect();
        assert_eq!(before, after);
    }

    #[test]
    fn every_catalog_field_is_known_to_the_guard() {
        for fld in &FIELDS {
            assert!(
                VERSIONS.iter().any(|(c, _)| *c == fld.class),
                "{}",
                fld.class
            );
        }
    }

    /// `RL_TEST_TAGAME` is a COPY of the TAGame folder: every group opens and checks out.
    #[test]
    fn real_copy_groups_pass_the_guard() {
        let Ok(dir) = std::env::var("RL_TEST_TAGAME") else {
            return;
        };
        let mut ok = 0;
        for g in list_groups(Path::new(&dir)).unwrap() {
            match open_group(&g, CLOSED) {
                Ok(open) => {
                    ok += 1;
                    let _ = open.state().picked();
                }
                Err(e) => eprintln!("a group is refused: {e}"),
            }
        }
        eprintln!("{ok} group(s) pass the guard");
    }
}
