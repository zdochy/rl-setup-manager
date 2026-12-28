//! Finds the save files of an account and picks the one to use. Read-only.
//!
//! Each account has a group of files in `SaveDataEpic\DBE_Production` (Epic) or
//! `SaveData\DBE_Production` (Steam, layout not verified on a real PC yet):
//! `<id>.save`, `<id>_1.save`, `<id>_2.save`. The game writes them in turn, so more than one
//! is valid at any time. Everything is read from the files themselves, never assumed.
//!
//! Choice: among the files that decrypt and parse, the highest `SaveTick` of the root object
//! wins (the game's own save counter, +1 per save). A tie goes to the newest modified time,
//! then the higher slot. Files that fail are listed with their error, never used.

use super::SaveError;
use super::crypto::{self, MAX_DATA};
use super::format::{self, SaveTree, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const GROUP_DIR: &str = "DBE_Production";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Platform {
    Epic,
    Steam,
}

impl Platform {
    fn folder(self) -> &'static str {
        match self {
            Self::Epic => "SaveDataEpic",
            Self::Steam => "SaveData",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupFile {
    pub path: PathBuf,
    /// 0 for `<id>.save`, N for `<id>_N.save`.
    pub slot: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub platform: Platform,
    /// The account id as written in the file names. Never log or share it.
    pub account: String,
    pub files: Vec<GroupFile>,
}

#[derive(Debug, Clone)]
pub struct Loaded {
    pub file: GroupFile,
    /// The file exactly as read, for backups and verification.
    pub bytes: Vec<u8>,
    pub tree: SaveTree,
    pub tick: Option<i64>,
    pub modified: Option<SystemTime>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub path: PathBuf,
    pub error: SaveError,
}

#[derive(Debug)]
pub struct GroupState {
    pub loaded: Vec<Loaded>,
    pub rejected: Vec<Rejected>,
    /// Index into `loaded`.
    pub picked: usize,
    /// Why this file was picked, in plain words.
    pub reason: String,
}

impl GroupState {
    pub fn picked(&self) -> &Loaded {
        &self.loaded[self.picked]
    }
}

/// `<id>.save` gives `(id, 0)`; `<id>_2.save` gives `(id, 2)`. Anything else is not ours.
pub fn parse_file_name(name: &str) -> Option<(String, u32)> {
    let stem = name
        .strip_suffix(".save")
        .or_else(|| name.strip_suffix(".SAVE"))?;
    let ok_id = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if let Some((id, n)) = stem.rsplit_once('_')
        && ok_id(id)
        && !n.is_empty()
        && n.len() <= 2
        && n.bytes().all(|b| b.is_ascii_digit())
    {
        return Some((id.to_string(), n.parse().ok()?));
    }
    ok_id(stem).then(|| (stem.to_string(), 0))
}

fn io_err(e: &std::io::Error) -> SaveError {
    SaveError::Io(e.to_string())
}

/// Where a platform keeps the save files, under the game's `TAGame` folder.
pub fn save_dir(tagame: &Path, platform: Platform) -> PathBuf {
    tagame.join(platform.folder()).join(GROUP_DIR)
}

/// Lists the account groups under the game's `TAGame` folder. Only reads directory names.
pub fn list_groups(tagame: &Path) -> Result<Vec<Group>, SaveError> {
    let mut groups: Vec<Group> = Vec::new();
    for platform in [Platform::Epic, Platform::Steam] {
        let dir = save_dir(tagame, platform);
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(io_err(&e)),
        };
        for entry in entries {
            let entry = entry.map_err(|e| io_err(&e))?;
            // Regular files only: a link or a folder is never followed.
            if !entry.file_type().map_err(|e| io_err(&e))?.is_file() {
                continue;
            }
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let Some((account, slot)) = parse_file_name(&name) else {
                continue;
            };
            let file = GroupFile {
                path: entry.path(),
                slot,
            };
            match groups
                .iter_mut()
                .find(|g| g.platform == platform && g.account == account)
            {
                Some(g) => g.files.push(file),
                None => groups.push(Group {
                    platform,
                    account,
                    files: vec![file],
                }),
            }
        }
    }
    for g in &mut groups {
        g.files.sort_by_key(|f| f.slot);
    }
    groups.sort_by(|a, b| (a.platform, &a.account).cmp(&(b.platform, &b.account)));
    Ok(groups)
}

/// The save counter of the root object, when it has one.
pub fn save_tick(tree: &format::SaveTree) -> Option<i64> {
    tree.objects.first().and_then(|root| {
        root.props.iter().find_map(|p| match (&*p.name, &p.value) {
            ("SaveTick", Value::Int(t)) => Some(i64::from(*t)),
            _ => None,
        })
    })
}

fn read_one(file: &GroupFile) -> Result<Loaded, SaveError> {
    let meta = fs::metadata(&file.path).map_err(|e| io_err(&e))?;
    // Refuse before reading: a huge file must not be loaded to find out it is bad.
    if meta.len() > (MAX_DATA + 8) as u64 {
        return Err(SaveError::TooLarge(
            usize::try_from(meta.len()).unwrap_or(usize::MAX),
        ));
    }
    let bytes = fs::read(&file.path).map_err(|e| io_err(&e))?;
    let tree = format::parse(&crypto::unseal(&bytes)?)?;
    let tick = save_tick(&tree);
    Ok(Loaded {
        file: file.clone(),
        bytes,
        tree,
        tick,
        modified: meta.modified().ok(),
    })
}

fn name_of(l: &Loaded) -> String {
    match l.file.slot {
        0 => "the base file".to_string(),
        n => format!("slot _{n}"),
    }
}

/// Reads every file of the group and picks the one to use. Fails if none is usable.
pub fn load(group: &Group) -> Result<GroupState, SaveError> {
    let mut loaded = Vec::new();
    let mut rejected = Vec::new();
    for file in &group.files {
        match read_one(file) {
            Ok(l) => loaded.push(l),
            Err(error) => rejected.push(Rejected {
                path: file.path.clone(),
                error,
            }),
        }
    }
    if loaded.is_empty() {
        return Err(SaveError::NoUsableFile);
    }
    let key = |l: &Loaded| (l.tick.unwrap_or(i64::MIN), l.modified, l.file.slot);
    let picked = (0..loaded.len())
        .max_by_key(|&i| key(&loaded[i]))
        .ok_or(SaveError::NoUsableFile)?;
    let reason = explain(&loaded, picked, rejected.len());
    Ok(GroupState {
        loaded,
        rejected,
        picked,
        reason,
    })
}

fn explain(loaded: &[Loaded], picked: usize, rejected: usize) -> String {
    let p = &loaded[picked];
    let mut why = if loaded.len() == 1 {
        format!("{} is the only file that reads correctly", name_of(p))
    } else {
        let others: Vec<&Loaded> = loaded
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != picked)
            .map(|(_, l)| l)
            .collect();
        let best_other = others.iter().filter_map(|l| l.tick).max();
        match (p.tick, best_other) {
            (Some(t), Some(o)) if t > o => {
                format!(
                    "{} has the highest SaveTick ({t}, others up to {o})",
                    name_of(p)
                )
            }
            (Some(t), Some(o)) if t == o => {
                format!(
                    "{} ties on SaveTick ({t}); newest modified time wins",
                    name_of(p)
                )
            }
            (Some(t), None) => format!("{} is the only one with a SaveTick ({t})", name_of(p)),
            _ => format!(
                "{} wins by modified time and slot (no usable SaveTick)",
                name_of(p)
            ),
        }
    };
    let newest_mtime = loaded.iter().filter_map(|l| l.modified).max();
    if loaded.len() > 1 && p.modified.is_some() && p.modified != newest_mtime {
        why.push_str("; its modified time is older than another file's, the SaveTick wins");
    }
    if rejected > 0 {
        why.push_str(&format!("; {rejected} other file(s) were rejected"));
    }
    why
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::format::fixtures::sample_tree;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;

    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "rlsm-test-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn group_dir(&self, platform: Platform) -> PathBuf {
            let d = self.0.join(platform.folder()).join(GROUP_DIR);
            fs::create_dir_all(&d).unwrap();
            d
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn save_bytes(tick: i32) -> Vec<u8> {
        let mut tree = sample_tree();
        for p in &mut tree.objects[0].props {
            if p.name == "SaveTick" {
                p.value = Value::Int(tick);
            }
        }
        crypto::seal(&format::serialize(&tree).unwrap()).unwrap()
    }

    fn put(dir: &Path, name: &str, bytes: &[u8], age_secs: u64) {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        let t = SystemTime::now() - Duration::from_secs(age_secs);
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(t)
            .unwrap();
    }

    #[test]
    fn file_names() {
        assert_eq!(parse_file_name("abc123.save"), Some(("abc123".into(), 0)));
        assert_eq!(parse_file_name("abc123_1.save"), Some(("abc123".into(), 1)));
        assert_eq!(parse_file_name("abc123_2.save"), Some(("abc123".into(), 2)));
        assert_eq!(
            parse_file_name("76561198000000000_2.save"),
            Some(("76561198000000000".into(), 2))
        );
        for bad in [
            ".save",
            "_1.save",
            "abc.save.bak",
            "abc.txt",
            "a b.save",
            "abc_x.save",
            "abc_123.save",
            "",
        ] {
            assert_eq!(parse_file_name(bad), None, "{bad}");
        }
    }

    #[test]
    fn groups_are_found_per_account_and_platform() {
        let t = TempDir::new();
        let epic = t.group_dir(Platform::Epic);
        let steam = t.group_dir(Platform::Steam);
        for n in [
            "aaa.save",
            "aaa_1.save",
            "aaa_2.save",
            "bbb_2.save",
            "notes.txt",
            "aaa.save.tmp",
        ] {
            put(&epic, n, b"x", 0);
        }
        put(&steam, "765_1.save", b"x", 0);
        fs::create_dir(epic.join("ccc.save")).unwrap(); // a folder named like a save is ignored
        let groups = list_groups(&t.0).unwrap();
        let summary: Vec<(Platform, &str, Vec<u32>)> = groups
            .iter()
            .map(|g| {
                (
                    g.platform,
                    g.account.as_str(),
                    g.files.iter().map(|f| f.slot).collect(),
                )
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                (Platform::Epic, "aaa", vec![0, 1, 2]),
                (Platform::Epic, "bbb", vec![2]),
                (Platform::Steam, "765", vec![1]),
            ]
        );
        assert!(list_groups(&t.0.join("missing")).unwrap().is_empty());
    }

    #[test]
    fn highest_save_tick_wins_even_if_older_on_disk() {
        let t = TempDir::new();
        let d = t.group_dir(Platform::Epic);
        put(&d, "a_1.save", &save_bytes(100), 10); // newest on disk, lower tick
        put(&d, "a_2.save", &save_bytes(101), 500); // oldest on disk, higher tick
        let state = load(&list_groups(&t.0).unwrap()[0]).unwrap();
        assert_eq!(state.picked().file.slot, 2);
        assert!(
            state.reason.contains("highest SaveTick"),
            "{}",
            state.reason
        );
        assert!(state.reason.contains("older"), "{}", state.reason);
        assert!(state.rejected.is_empty());
    }

    #[test]
    fn tick_tie_goes_to_newest_modified_time() {
        let t = TempDir::new();
        let d = t.group_dir(Platform::Epic);
        put(&d, "a.save", &save_bytes(7), 300);
        put(&d, "a_2.save", &save_bytes(7), 30);
        let state = load(&list_groups(&t.0).unwrap()[0]).unwrap();
        assert_eq!(state.picked().file.slot, 2);
        assert!(state.reason.contains("ties"), "{}", state.reason);
    }

    #[test]
    fn damaged_files_are_rejected_not_used() {
        let t = TempDir::new();
        let d = t.group_dir(Platform::Epic);
        let mut bad = save_bytes(999);
        let last = bad.len() - 1;
        bad[last] ^= 1;
        put(&d, "a_1.save", &bad, 0); // highest tick, but broken
        put(&d, "a_2.save", &save_bytes(5), 0);
        put(&d, "a.save", b"short", 0);
        let state = load(&list_groups(&t.0).unwrap()[0]).unwrap();
        assert_eq!(state.picked().file.slot, 2);
        assert_eq!(state.loaded.len(), 1);
        assert_eq!(state.rejected.len(), 2);
        assert!(state.reason.contains("only file"), "{}", state.reason);
        assert!(state.reason.contains("rejected"), "{}", state.reason);
        assert!(
            state
                .rejected
                .iter()
                .any(|r| r.error == SaveError::BadChecksum)
        );
    }

    #[test]
    fn no_usable_file_is_an_error() {
        let t = TempDir::new();
        let d = t.group_dir(Platform::Epic);
        put(&d, "a.save", &[0u8; 64], 0);
        put(&d, "a_1.save", b"", 0);
        assert_eq!(
            load(&list_groups(&t.0).unwrap()[0]).unwrap_err(),
            SaveError::NoUsableFile
        );
    }

    #[test]
    fn load_never_writes() {
        let t = TempDir::new();
        let d = t.group_dir(Platform::Epic);
        put(&d, "a.save", &save_bytes(1), 0);
        let before = fs::read_dir(&d).unwrap().count();
        let g = list_groups(&t.0).unwrap();
        let state = load(&g[0]).unwrap();
        assert_eq!(fs::read(&g[0].files[0].path).unwrap(), state.picked().bytes);
        assert_eq!(fs::read_dir(&d).unwrap().count(), before);
    }

    /// `RL_TEST_TAGAME` points to a COPY of the TAGame folder (outside the repo).
    #[test]
    fn real_copy_picks_the_newest_file() {
        let Ok(dir) = std::env::var("RL_TEST_TAGAME") else {
            return;
        };
        for g in list_groups(Path::new(&dir)).unwrap() {
            let Ok(state) = load(&g) else { continue };
            let best = state.loaded.iter().filter_map(|l| l.tick).max();
            assert_eq!(state.picked().tick, best);
            eprintln!(
                "{} files, picked slot {}: {}",
                g.files.len(),
                state.picked().file.slot,
                state.reason
            );
        }
    }
}
