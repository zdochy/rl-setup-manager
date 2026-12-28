//! What the front may ask. Every function here is plain Rust over explicit folders, so it is
//! tested without a window. The front never sees a path to the game: it names an account
//! (as listed here), a preset file and a backup, and this module resolves them.
//!
//! Every read and write goes through `save::guard`: game closed, formats and versions as
//! mapped, backup first, verify after, restore on failure.

use crate::game::GameStatus;
use crate::pros;
use crate::save::SaveError;
use crate::save::category::{self, Category};
use crate::save::diff;
use crate::save::files::{self, Group, Platform};
use crate::save::format::Value;
use crate::save::guard::{self, OpenGroup};
use crate::save::preset;
use crate::save::settings::{self, Field};
use crate::save::share;
#[cfg(test)]
use crate::save::{crypto, format};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_PRESET_BYTES: u64 = 2 * 1024 * 1024;
const PRESET_SUFFIX: &str = ".preset.json";
/// In each backup folder: which platform its files came from ("epic" or "steam").
const PLATFORM_NOTE: &str = "platform.txt";

/// Where things are. `tagame` is `Documents\My Games\Rocket League\TAGame`, `data` is
/// `Documents\RL Setup Manager` (presets and backups live there, outside the game folder).
#[derive(Debug, Clone)]
pub struct Env {
    pub tagame: PathBuf,
    pub data: PathBuf,
}

impl Env {
    pub fn from_documents(documents: &Path) -> Self {
        Self {
            tagame: documents
                .join("My Games")
                .join("Rocket League")
                .join("TAGame"),
            data: documents.join("RL Setup Manager"),
        }
    }
    fn presets(&self) -> PathBuf {
        self.data.join("presets")
    }
    fn backups(&self) -> PathBuf {
        self.data.join("backups")
    }
    /// Which account each preset was made from. A local note, never inside a preset (presets are shared).
    fn origins(&self) -> PathBuf {
        self.data.join("preset-accounts.json")
    }
}

type Status<'a> = &'a dyn Fn() -> GameStatus;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

// ---------------------------------------------------------------- accounts

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct FileInfo {
    pub slot: u32,
    pub tick: Option<i64>,
    pub picked: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct AccountInfo {
    /// Opaque name to pass back to the other calls.
    pub account: String,
    pub platform: &'static str,
    /// `false` when we refuse to touch it (other format or versions, unreadable file).
    pub usable: bool,
    /// Why it is not usable, or why a file was picked, in plain words.
    pub note: String,
    pub files: Vec<FileInfo>,
    /// Newest modified time of the group's files, seconds since 1970. This also moves when
    /// we write, so the front keeps the player's own choice and only uses it as a hint.
    pub last_modified: Option<u64>,
    /// "FOV 110, distance 300" of the file that would be used, to recognise the account.
    pub camera: Option<String>,
}

fn last_modified(group: &Group) -> Option<u64> {
    group
        .files
        .iter()
        .filter_map(|f| fs::metadata(&f.path).and_then(|m| m.modified()).ok())
        .filter_map(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .max()
}

fn camera_summary(open: &OpenGroup) -> Option<String> {
    let show = |path: &str| {
        let f = settings::find_field(settings::CAMERA, path)?;
        Some(preset::describe(&open.read(f).ok()?))
    };
    Some(format!(
        "FOV {}, distance {}",
        show("/Camera/FOV")?,
        show("/Camera/Distance")?
    ))
}

fn platform_name(p: Platform) -> &'static str {
    match p {
        Platform::Epic => "epic",
        Platform::Steam => "steam",
    }
}

fn platform_from_name(name: &str) -> Option<Platform> {
    [Platform::Epic, Platform::Steam]
        .into_iter()
        .find(|p| platform_name(*p) == name)
}

fn find_group(env: &Env, account: &str) -> Result<Group, String> {
    let found: Vec<Group> = files::list_groups(&env.tagame)
        .map_err(err)?
        .into_iter()
        .filter(|g| g.account == account)
        .collect::<Vec<_>>();
    // The same name on two platforms is never guessed.
    match <[Group; 1]>::try_from(found) {
        Ok([g]) => Ok(g),
        Err(v) if v.is_empty() => Err("this account was not found".into()),
        Err(_) => Err("this account name exists on two platforms; nothing was touched".into()),
    }
}

fn open(env: &Env, account: &str, status: Status) -> Result<(Group, OpenGroup), String> {
    let group = find_group(env, account)?;
    let open = guard::open_group(&group, status).map_err(err)?;
    Ok((group, open))
}

/// Lists the accounts that have save files. Needs the game closed (it reads the files).
pub fn accounts(env: &Env, status: Status) -> Result<Vec<AccountInfo>, String> {
    let mut out = Vec::new();
    for group in files::list_groups(&env.tagame).map_err(err)? {
        let mut camera = None;
        let (usable, note, files) = match guard::open_group(&group, status) {
            Ok(open) => {
                camera = camera_summary(&open);
                let st = open.state();
                let files = st
                    .loaded
                    .iter()
                    .enumerate()
                    .map(|(i, l)| FileInfo {
                        slot: l.file.slot,
                        tick: l.tick,
                        picked: i == st.picked,
                    })
                    .collect();
                (true, st.reason.clone(), files)
            }
            Err(SaveError::GameNotClosed) => return Err(err(SaveError::GameNotClosed)),
            Err(e) => {
                let why = err(e);
                let why = why.strip_prefix("unsupported save: ").unwrap_or(&why);
                (false, why.to_string(), Vec::new())
            }
        };
        out.push(AccountInfo {
            account: group.account.clone(),
            platform: platform_name(group.platform),
            usable,
            note,
            files,
            last_modified: last_modified(&group),
            camera,
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------- reading settings

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct FieldView {
    /// `class` + `path`, the name used in presets.
    pub id: String,
    /// Readable value, or "(default)" when the file stores nothing.
    pub value: String,
    pub stored: bool,
    /// The default, when we know it for sure ("270"); `None` when we do not.
    pub default: Option<String>,
}

fn id_of(f: &Field) -> String {
    format!("{}{}", f.class, f.path())
}

/// The managed settings of the account's newest file.
pub fn current(env: &Env, account: &str, status: Status) -> Result<Vec<FieldView>, String> {
    let (_, open) = open(env, account, status)?;
    settings::FIELDS
        .iter()
        .map(|f| {
            let v = open.read(f).map_err(err)?;
            Ok(FieldView {
                id: id_of(f),
                value: preset::describe(&v),
                stored: v.is_some(),
                default: settings::default_value_of(f).map(|d| preset::describe(&Some(d))),
            })
        })
        .collect()
}

// ---------------------------------------------------------------- presets

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct PresetInfo {
    pub file: String,
    pub name: String,
    pub fields: usize,
    /// The categories the preset holds, with the number of settings in each.
    pub categories: Vec<CategoryCount>,
    /// Set when the file is refused; the other fields are then empty.
    pub problem: Option<String>,
    /// The account it was made from on this PC (same names as `AccountInfo::account`); `None` for
    /// a preset from a code, a copy or an older save.
    pub account: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct CategoryCount {
    pub category: &'static str,
    pub fields: usize,
}

/// The categories of the app, for the front (one source of truth: `save::category`).
pub fn categories() -> Vec<category::CategoryInfo> {
    category::list()
}

fn counts(p: &preset::Preset) -> Vec<CategoryCount> {
    p.categories
        .iter()
        .map(|c| CategoryCount {
            category: c.id(),
            fields: p
                .edits
                .iter()
                .filter(|(f, _)| Category::of(f) == *c)
                .count(),
        })
        .collect()
}

/// Names Windows treats as devices, whatever the extension ("nul.preset.json" is the null device).
const RESERVED: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// A preset file name must be plain: no folders, no `..`, only safe characters, and nothing
/// Windows would read differently (device names, trailing dots or spaces).
fn check_preset_file(file: &str) -> Result<(), String> {
    let stem = file.strip_suffix(PRESET_SUFFIX).unwrap_or("");
    let first_part = stem
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_lowercase();
    let ok = !stem.is_empty()
        && stem.len() <= 80
        && !stem.starts_with('.')
        && !stem.ends_with(['.', ' '])
        && !stem.starts_with(' ')
        && !RESERVED.contains(&first_part.as_str())
        && stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.'));
    if ok {
        Ok(())
    } else {
        Err("not a valid preset file name".into())
    }
}

fn read_preset(env: &Env, file: &str) -> Result<preset::Preset, String> {
    check_preset_file(file)?;
    let mut bytes = Vec::new();
    fs::File::open(env.presets().join(file))
        .and_then(|f| f.take(MAX_PRESET_BYTES + 1).read_to_end(&mut bytes))
        .map_err(err)?;
    preset::parse(&bytes).map_err(err)
}

/// The saved preset -> account notes. A missing, damaged or oversized file reads as no notes.
fn read_origins(env: &Env) -> std::collections::HashMap<String, String> {
    let mut bytes = Vec::new();
    let read = fs::File::open(env.origins()).and_then(|f| f.take(1 << 20).read_to_end(&mut bytes));
    if read.is_err() {
        return Default::default();
    }
    serde_json::from_slice(&bytes).unwrap_or_default()
}

/// Notes which account a new preset came from. Best effort: the preset is already saved, so a
/// failure here is not an error for the player.
fn remember_origin(env: &Env, file: &str, account: &str) {
    let mut all = read_origins(env);
    all.insert(file.to_string(), account.to_string());
    if let Ok(text) = serde_json::to_string_pretty(&all) {
        let _ = fs::write(env.origins(), text);
    }
}

/// The presets in the presets folder. A bad one is listed with its problem, never hidden.
pub fn presets(env: &Env) -> Result<Vec<PresetInfo>, String> {
    let Ok(dir) = fs::read_dir(env.presets()) else {
        return Ok(Vec::new());
    };
    let mut names: Vec<String> = dir
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(PRESET_SUFFIX))
        .collect();
    names.sort();
    let origins = read_origins(env);
    Ok(names
        .into_iter()
        .map(|file| match read_preset(env, &file) {
            Ok(p) => {
                let categories = counts(&p);
                PresetInfo {
                    account: origins.get(&file).cloned(),
                    file,
                    name: p.name,
                    fields: p.edits.len(),
                    categories,
                    problem: None,
                }
            }
            Err(e) => PresetInfo {
                account: None,
                file,
                name: String::new(),
                fields: 0,
                categories: Vec::new(),
                problem: Some(e),
            },
        })
        .collect())
}

/// Saves the account's current managed settings as a new preset. Never overwrites.
/// `categories`: the ids to save; `None` saves them all.
pub fn save_current_as_preset(
    env: &Env,
    account: &str,
    name: &str,
    categories: Option<&[String]>,
    status: Status,
) -> Result<SavedPreset, String> {
    let name = name.trim();
    let file = format!("{name}{PRESET_SUFFIX}");
    check_preset_file(&file)?;
    let cats: Vec<Category> = match categories {
        None => category::ALL.to_vec(),
        Some(ids) => ids
            .iter()
            .map(|id| Category::from_id(id).ok_or_else(|| "unknown category".to_string()))
            .collect::<Result<_, _>>()?,
    };
    if cats.is_empty() {
        return Err("pick at least one category to save".into());
    }
    let (_, open) = open(env, account, status)?;
    let text = preset::export_categories(&open.state().picked().tree, name, &cats).map_err(err)?;
    let saved = write_new_preset(env, &file, &text)?;
    remember_origin(env, &file, account);
    Ok(saved)
}

/// Writes a new preset file (never over an existing one) and reads it back.
fn write_new_preset(env: &Env, file: &str, text: &str) -> Result<SavedPreset, String> {
    fs::create_dir_all(env.presets()).map_err(err)?;
    let mut f = fs::File::options()
        .write(true)
        .create_new(true)
        .open(env.presets().join(file))
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                "a preset with this name already exists".to_string()
            } else {
                err(e)
            }
        })?;
    std::io::Write::write_all(&mut f, text.as_bytes()).map_err(err)?;
    f.sync_all().map_err(err)?;
    drop(f);
    // Read it back: report success only if the file is really there and complete.
    let path = env.presets().join(file);
    let back = fs::read_to_string(&path)
        .map_err(|e| format!("the preset was written but cannot be read back: {e}"))?;
    if back != text {
        return Err("the preset on disk is not what was written".into());
    }
    let full = fs::canonicalize(&path)
        .unwrap_or(path)
        .display()
        .to_string();
    Ok(SavedPreset {
        file: file.to_string(),
        // Windows gives `\\?\C:\...`; players know `C:\...`.
        path: full.strip_prefix(r"\\?\").unwrap_or(&full).to_string(),
    })
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct SavedPreset {
    pub file: String,
    /// Where the file was written, so the player can find it.
    pub path: String,
}

// ---------------------------------------------------------------- pro players

#[derive(Debug, Serialize, PartialEq)]
pub struct CameraRow {
    pub label: &'static str,
    /// The value in your game now (`None` when the file stores nothing and we do not know the default).
    pub game: Option<String>,
    pub pro: String,
    pub differs: bool,
}

const CAMERA_LABELS: [(&str, &str); 7] = [
    ("/Camera/FOV", "Field of view"),
    ("/Camera/Distance", "Distance"),
    ("/Camera/Height", "Height"),
    ("/Camera/Pitch", "Angle"),
    ("/Camera/Stiffness", "Stiffness"),
    ("/Camera/SwivelSpeed", "Swivel speed"),
    ("/Camera/TransitionSpeed", "Transition speed"),
];

/// The player's camera written onto a copy of the newest save: every other setting stays as it is.
fn tree_with_pro_camera(
    open: &OpenGroup,
    id: &str,
) -> Result<crate::save::format::SaveTree, String> {
    let mut tree = open.state().picked().tree.clone();
    for (path, v) in pros::camera_edits(id)? {
        let field = settings::find_field(settings::CAMERA, path).ok_or("camera field missing")?;
        settings::write(&mut tree, field, Some(Value::float(v))).map_err(err)?;
    }
    Ok(tree)
}

/// Your camera next to the player's. Reads the save, writes nothing.
pub fn pro_camera_compare(
    env: &Env,
    account: &str,
    id: &str,
    status: Status,
) -> Result<Vec<CameraRow>, String> {
    let (_, open) = open(env, account, status)?;
    let edited = tree_with_pro_camera(&open, id)?;
    let listed: Vec<&str> = pros::camera_edits(id)?.iter().map(|(p, _)| *p).collect();
    let mut rows = Vec::new();
    for (path, label) in CAMERA_LABELS {
        if !listed.contains(&path) {
            continue;
        }
        let field = settings::find_field(settings::CAMERA, path).ok_or("camera field missing")?;
        let now = settings::read_or_default(&open.state().picked().tree, field).map_err(err)?;
        let then = settings::read_or_default(&edited, field).map_err(err)?;
        rows.push(CameraRow {
            label,
            game: now.as_ref().map(|v| preset::describe(&Some(v.clone()))),
            pro: preset::describe(&then),
            differs: now != then,
        });
    }
    Ok(rows)
}

/// Saves the player's camera as a new preset with only the Camera category. Camera settings the
/// player does not list (free cam and the like) are taken from your game as it is now.
pub fn pro_to_preset(
    env: &Env,
    account: &str,
    id: &str,
    name: &str,
    status: Status,
) -> Result<SavedPreset, String> {
    let name = name.trim();
    let file = format!("{name}{PRESET_SUFFIX}");
    check_preset_file(&file)?;
    let (_, open) = open(env, account, status)?;
    let tree = tree_with_pro_camera(&open, id)?;
    let text = preset::export_categories(&tree, name, &[Category::Camera]).map_err(err)?;
    fs::create_dir_all(env.presets()).map_err(err)?;
    let saved = write_new_preset(env, &file, &text)?;
    remember_origin(env, &file, account);
    Ok(saved)
}

// ---------------------------------------------------------------- bindings (read only)

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct BindRow {
    /// As the game names them: `SteerLeft`, `XboxTypeS_A`.
    pub action: String,
    pub key: String,
    /// For people: "Steer left", "Q (negative)".
    pub action_label: String,
    pub key_label: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct BindingsView {
    pub keyboard: Vec<BindRow>,
    /// Only what the game stores: a pad button not listed here uses the game's default.
    pub controller: Vec<BindRow>,
}

fn bind_rows(open: &guard::OpenGroup, class: &str, name: &str) -> Result<Vec<BindRow>, String> {
    let field = settings::find_field(class, &format!("/{name}")).ok_or("unknown field")?;
    let Some(Value::Array { count, data }) = open.read(field).map_err(err)? else {
        return Ok(Vec::new());
    };
    Ok(settings::decode_bindings(count, &data)
        .map_err(err)?
        .iter()
        .map(|b| BindRow {
            action: b.action.clone(),
            key: b.key.clone(),
            action_label: diff::action_name(&b.action),
            key_label: diff::key_text(b),
        })
        .collect())
}

/// The key and pad bindings stored in the account's newest file. Reads only.
pub fn bindings(env: &Env, account: &str, status: Status) -> Result<BindingsView, String> {
    let (_, open) = open(env, account, status)?;
    Ok(BindingsView {
        keyboard: bind_rows(&open, settings::PC, "PCBindings")?,
        controller: bind_rows(&open, settings::GAMEPAD, "GamepadBindings")?,
    })
}

// ---------------------------------------------------------------- share codes

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ShareCode {
    pub code: String,
    pub chars: usize,
    pub categories: Vec<CategoryCount>,
}

/// A preset (or some of its categories) as a code. Reads the preset file only.
pub fn share_code(
    env: &Env,
    file: &str,
    categories: Option<&[String]>,
) -> Result<ShareCode, String> {
    let p = read_preset(env, file)?;
    let cats: Vec<Category> = match categories {
        None => p.categories.clone(),
        Some(ids) => ids
            .iter()
            .map(|id| Category::from_id(id).ok_or_else(|| "unknown category".to_string()))
            .collect::<Result<_, _>>()?,
    };
    if cats.is_empty() {
        return Err("pick at least one category to share".into());
    }
    if let Some(c) = cats.iter().find(|c| !p.categories.contains(c)) {
        return Err(format!("this preset has no {} settings", c.label()));
    }
    let code = share::encode(&cats, &p.edits)?;
    let held = preset::Preset {
        name: p.name,
        categories: cats,
        edits: p.edits,
    };
    Ok(ShareCode {
        chars: code.len(),
        code,
        categories: counts(&held),
    })
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ClampView {
    /// `class` + `path`, like `FieldView::id`.
    pub id: String,
    pub from: String,
    pub to: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ImportReview {
    pub categories: Vec<CategoryCount>,
    pub fields: usize,
    /// Values outside the game's range that were set to the nearest limit.
    pub clamped: Vec<ClampView>,
    pub chars: usize,
}

/// Reads and checks a pasted code. Writes nothing.
pub fn import_check(code: &str) -> Result<ImportReview, String> {
    let c = share::decode(code)?;
    let held = preset::Preset {
        name: String::new(),
        categories: c.categories.clone(),
        edits: c.edits.clone(),
    };
    Ok(ImportReview {
        categories: counts(&held),
        fields: c.edits.len(),
        clamped: c
            .clamped
            .iter()
            .map(|x| ClampView {
                id: id_of(x.field),
                from: x.from.clone(),
                to: x.to.clone(),
            })
            .collect(),
        chars: c.chars,
    })
}

/// Saves a code as a new preset file. Never applies anything and never overwrites a file.
pub fn import_save(env: &Env, code: &str, name: &str) -> Result<SavedPreset, String> {
    let name = name.trim();
    let file = format!("{name}{PRESET_SUFFIX}");
    check_preset_file(&file)?;
    let c = share::decode(code)?;
    let text = preset::to_json(name, &c.categories, &c.edits).map_err(err)?;
    // What we write must pass the same checks as any preset file.
    preset::parse(text.as_bytes()).map_err(err)?;
    fs::create_dir_all(env.presets()).map_err(err)?;
    write_new_preset(env, &file, &text)
}

// ---------------------------------------------------------------- apply

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct DiffRow {
    /// The field (`class` + path). Several rows can share it: one per changed binding.
    pub id: String,
    /// What changed inside an array field ("Steer left"); `None` for a plain setting.
    pub label: Option<String>,
    pub current: String,
    pub new: String,
}

/// The readable rows of one changed field: one per changed binding or option.
fn diff_rows(
    field: &Field,
    now: &Option<crate::save::format::Value>,
    then: &Option<crate::save::format::Value>,
) -> Vec<DiffRow> {
    diff::changes(field, now, then, preset::describe)
        .into_iter()
        .map(|c| DiffRow {
            id: id_of(field),
            label: c.label,
            current: c.current,
            new: c.new,
        })
        .collect()
}

type Edits = Vec<(&'static Field, Option<crate::save::format::Value>)>;

/// The edits of a preset that would change this account: a value equal to the default
/// counts as "not stored".
fn changes(open: &OpenGroup, p: &preset::Preset) -> Result<(Edits, Vec<DiffRow>), String> {
    let (mut edits, mut rows) = (Vec::new(), Vec::new());
    for (field, want) in &p.edits {
        let want = want
            .clone()
            .filter(|v| settings::default_value_of(field).as_ref() != Some(v));
        let now = open.read(field).map_err(err)?;
        if now != want {
            rows.extend(diff_rows(field, &now, &want));
            edits.push((*field, want));
        }
    }
    Ok((edits, rows))
}

/// What applying the preset would change. Writes nothing.
pub fn preview(
    env: &Env,
    account: &str,
    file: &str,
    status: Status,
) -> Result<Vec<DiffRow>, String> {
    let p = read_preset(env, file)?;
    let (_, open) = open(env, account, status)?;
    changes(&open, &p).map(|(_, rows)| rows)
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ApplyReport {
    pub changed: usize,
    /// Backup id to give to `restore`; empty when nothing had to change.
    pub backup: String,
}

/// Days since 1970-01-01 to a civil date (proleptic Gregorian).
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn stamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as i64;
    let (y, m, d) = civil(secs.div_euclid(86_400));
    let t = secs.rem_euclid(86_400);
    format!(
        "{y:04}{m:02}{d:02}-{:02}{:02}{:02}",
        t / 3600,
        t % 3600 / 60,
        t % 60
    )
}

/// A backup id that does not exist yet (a second one in the same second gets `-2`, `-3`).
fn fresh_backup_id(env: &Env) -> String {
    let base = stamp();
    let mut id = base.clone();
    let mut n = 1;
    while env.backups().join(&id).exists() {
        n += 1;
        id = format!("{base}-{n}");
    }
    id
}

/// Applies a preset to the account: every file of the group, backup first.
pub fn apply(env: &Env, account: &str, file: &str, status: Status) -> Result<ApplyReport, String> {
    let p = read_preset(env, file)?;
    let (group, open) = open(env, account, status)?;
    let (edits, _) = changes(&open, &p)?;
    write_edits(env, group.platform, &open, &edits, status)
}

/// Commits a plan with a fresh backup, and notes which platform the backed-up files belong to.
/// Returns the backup's id.
fn commit(
    env: &Env,
    platform: Platform,
    plan: &[guard::Planned],
    status: Status,
) -> Result<String, String> {
    let id = fresh_backup_id(env);
    let dir = env.backups().join(&id);
    guard::commit(plan, &dir, status).map_err(err)?;
    // The files are written and verified: a note that fails must not turn that into an error.
    // Without it a restore still works, unless both platforms have this account.
    let _ = fs::write(dir.join(PLATFORM_NOTE), platform_name(platform));
    Ok(id)
}

/// One backup, one write of every file (oldest first), read-back, auto-restore: see `guard`.
/// No backup and no write when there is nothing to change.
fn write_edits(
    env: &Env,
    platform: Platform,
    open: &OpenGroup,
    edits: &Edits,
    status: Status,
) -> Result<ApplyReport, String> {
    if edits.is_empty() {
        return Ok(ApplyReport {
            changed: 0,
            backup: String::new(),
        });
    }
    let plan = open.plan(edits).map_err(err)?;
    let backup = commit(env, platform, &plan, status)?;
    Ok(ApplyReport {
        changed: edits.len(),
        backup,
    })
}

// ---------------------------------------------------------------- mixing categories

/// One category of a mix: a preset file to take it from, or `None` to keep the game's.
#[derive(Debug, Deserialize)]
pub struct MixChoice {
    pub category: String,
    pub preset: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct MixGroup {
    pub category: &'static str,
    /// The preset file the category comes from, and its name.
    pub preset: String,
    pub name: String,
    /// What changes in this category; empty when the game already matches.
    pub rows: Vec<DiffRow>,
    /// When the preset file was saved (seconds since 1970), if the system says.
    pub saved: Option<i64>,
    /// The preset file is older than the save file it would change: the player may have
    /// changed things in the game since.
    pub older_than_game: bool,
}

fn modified(path: &Path) -> Option<i64> {
    let t = fs::metadata(path).ok()?.modified().ok()?;
    let secs = t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    i64::try_from(secs).ok()
}

/// The edits and the per-category groups of a mix. Fails on an unknown or repeated category,
/// or when a preset does not hold the category it is asked for.
fn mix(
    env: &Env,
    open: &OpenGroup,
    choices: &[MixChoice],
) -> Result<(Edits, Vec<MixGroup>), String> {
    let mut seen: Vec<Category> = Vec::new();
    let mut cache: Vec<(String, preset::Preset)> = Vec::new();
    let (mut edits, mut groups) = (Vec::new(), Vec::new());
    for choice in choices {
        let cat = Category::from_id(&choice.category).ok_or("unknown category")?;
        if seen.contains(&cat) {
            return Err(format!("{} is chosen twice", cat.label()));
        }
        seen.push(cat);
        let Some(file) = &choice.preset else {
            continue;
        };
        if !cache.iter().any(|(f, _)| f == file) {
            cache.push((file.clone(), read_preset(env, file)?));
        }
        let p = &cache
            .iter()
            .find(|(f, _)| f == file)
            .expect("just cached")
            .1;
        if !p.categories.contains(&cat) {
            return Err(format!("{} has no {} settings", p.name, cat.label()));
        }
        let part = preset::Preset {
            name: p.name.clone(),
            categories: vec![cat],
            edits: p
                .edits
                .iter()
                .filter(|(f, _)| Category::of(f) == cat)
                .cloned()
                .collect(),
        };
        let (e, rows) = changes(open, &part)?;
        edits.extend(e);
        let saved = modified(&env.presets().join(file));
        let game = modified(&open.state().picked().file.path);
        groups.push(MixGroup {
            category: cat.id(),
            preset: file.clone(),
            name: p.name.clone(),
            rows,
            saved,
            older_than_game: matches!((saved, game), (Some(s), Some(g)) if s < g),
        });
    }
    Ok((edits, groups))
}

/// What a mix would change, per category. Writes nothing.
pub fn preview_mix(
    env: &Env,
    account: &str,
    choices: &[MixChoice],
    status: Status,
) -> Result<Vec<MixGroup>, String> {
    let (_, open) = open(env, account, status)?;
    mix(env, &open, choices).map(|(_, groups)| groups)
}

/// Applies a mix: one backup, one write of the group's files.
pub fn apply_mix(
    env: &Env,
    account: &str,
    choices: &[MixChoice],
    status: Status,
) -> Result<ApplyReport, String> {
    let (group, open) = open(env, account, status)?;
    let (edits, _) = mix(env, &open, choices)?;
    write_edits(env, group.platform, &open, &edits, status)
}

// ---------------------------------------------------------------- backups

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct BackupInfo {
    pub id: String,
    pub files: usize,
    /// The accounts whose files are in it (the same names as `AccountInfo::account`). Used by the
    /// front to say "Epic account 4"; never shown as is.
    pub accounts: Vec<String>,
}

fn valid_backup_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_digit() || c == '-')
}

/// The backups made by `apply`, newest first.
pub fn backups(env: &Env) -> Result<Vec<BackupInfo>, String> {
    let Ok(dir) = fs::read_dir(env.backups()) else {
        return Ok(Vec::new());
    };
    let mut out: Vec<BackupInfo> = dir
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| {
            let id = e
                .file_name()
                .into_string()
                .ok()
                .filter(|i| valid_backup_id(i))?;
            let mut accounts: Vec<String> = Vec::new();
            let mut files = 0;
            for f in fs::read_dir(e.path()).ok()?.filter_map(Result::ok) {
                let name = f.file_name().to_string_lossy().into_owned();
                if let Some(stem) = name.strip_suffix(".bak").filter(|s| s.ends_with(".save")) {
                    files += 1;
                    let found = files::parse_file_name(stem).map(|(account, _)| account);
                    if let Some(account) = found.filter(|a| !accounts.contains(a)) {
                        accounts.push(account);
                    }
                }
            }
            Some(BackupInfo {
                id,
                files,
                accounts,
            })
        })
        .collect();
    out.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(out)
}

/// The platform a backup goes back to: the one noted with it, else the only one possible.
fn backup_platform(env: &Env, dir: &Path, groups: &[Group]) -> Result<Platform, String> {
    if let Some(p) = fs::read_to_string(dir.join(PLATFORM_NOTE))
        .ok()
        .and_then(|t| platform_from_name(t.trim()))
    {
        return Ok(p);
    }
    match groups {
        [g] => return Ok(g.platform),
        [] => {}
        _ => {
            return Err("this account exists on Steam and Epic, and this backup does not say which one it is from; nothing was changed".into());
        }
    }
    // No file of the account is left: only sure when one platform is installed.
    let installed: Vec<Platform> = [Platform::Epic, Platform::Steam]
        .into_iter()
        .filter(|p| files::save_dir(&env.tagame, *p).is_dir())
        .collect();
    match installed[..] {
        [p] => Ok(p),
        _ => Err("can't tell which game folder this backup belongs to; nothing was changed".into()),
    }
}

/// Reads and checks a backup against the files it would replace. Writes nothing.
fn plan_restore(
    env: &Env,
    id: &str,
    status: Status,
) -> Result<(Platform, guard::RestorePlan), String> {
    if !valid_backup_id(id) {
        return Err("not a valid backup id".into());
    }
    guard::require_closed(status()).map_err(err)?;
    let dir = env.backups().join(id);
    let mut saves = Vec::new();
    let mut owner: Option<String> = None;
    for entry in fs::read_dir(&dir).map_err(err)? {
        let entry = entry.map_err(err)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(original) = name.strip_suffix(".bak") else {
            continue;
        };
        let (account, _) = files::parse_file_name(original)
            .ok_or("this backup holds a file that is not a save; nothing was changed")?;
        if owner.get_or_insert_with(|| account.clone()) != &account {
            return Err("this backup mixes several accounts; nothing was changed".into());
        }
        saves.push((original.to_string(), fs::read(entry.path()).map_err(err)?));
    }
    let owner = owner.ok_or("this backup holds no save file")?;
    let mut groups = files::list_groups(&env.tagame).map_err(err)?;
    groups.retain(|g| g.account == owner);
    let platform = backup_platform(env, &dir, &groups)?;
    let live = groups.iter().find(|g| g.platform == platform);
    let folder = files::save_dir(&env.tagame, platform);
    if !folder.is_dir() {
        return Err(
            "the game's save folder is missing: start the game once, close it, then try again"
                .into(),
        );
    }
    let saves: Vec<(PathBuf, Vec<u8>)> = saves
        .into_iter()
        .map(|(name, bytes)| (folder.join(name), bytes))
        .collect();
    let plan = guard::plan_restore(&saves, live).map_err(err)?;
    Ok((platform, plan))
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct RestorePreview {
    /// The managed settings that change. A restore puts whole files back, so an empty list does
    /// not mean that nothing changes: see `identical`.
    pub rows: Vec<DiffRow>,
    /// How many files are written.
    pub files: usize,
    pub live: guard::LiveFiles,
    /// The game files already are, byte for byte, what the backup holds.
    pub identical: bool,
}

/// What restoring a backup would change, compared with the save in use now.
/// Writes nothing; needs the game closed.
pub fn preview_restore(env: &Env, id: &str, status: Status) -> Result<RestorePreview, String> {
    let (_, plan) = plan_restore(env, id, status)?;
    let mut rows = Vec::new();
    if let Some(live) = &plan.now {
        for f in settings::FIELDS.iter() {
            let now = settings::read(live, f).map_err(err)?;
            let then = settings::read(&plan.back, f).map_err(err)?;
            if now != then {
                rows.extend(diff_rows(f, &now, &then));
            }
        }
    }
    Ok(RestorePreview {
        rows,
        files: plan.files.len(),
        live: plan.live,
        identical: plan.is_identical(),
    })
}

/// Puts a backup back (after making a new backup of what is there now). Returns the number of
/// files written: 0 when they already are what the backup holds.
pub fn restore(env: &Env, id: &str, status: Status) -> Result<usize, String> {
    let (platform, plan) = plan_restore(env, id, status)?;
    if plan.is_identical() {
        return Ok(0);
    }
    commit(env, platform, &plan.files, status)?;
    Ok(plan.files.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::format::{Value, fixtures::prop};
    use crate::save::guard::LiveFiles;
    use crate::save::settings::{CAMERA, VIDEO, find_field};
    use crate::save::testkit::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    const CLOSED: fn() -> GameStatus = || GameStatus::Closed;

    /// A fake Documents folder with one account of two synthetic files.
    struct Fixture {
        dir: TempDir,
        env: Env,
        account: String,
    }

    fn fixture() -> Fixture {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = TempDir::new();
        let g = write_group(
            &dir,
            &[("acc.save", good_tree(2)), ("acc_2.save", good_tree(1))],
        );
        let data = std::env::temp_dir().join(format!(
            "rlsm-data-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        Fixture {
            env: Env {
                tagame: dir.0.clone(),
                data,
            },
            account: g.account,
            dir,
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.env.data);
            let _ = &self.dir;
        }
    }

    fn fov_preset(env: &Env, name: &str, value: f32) {
        let mut t = good_tree(1);
        let f = find_field(CAMERA, "/Camera/FOV").unwrap();
        settings::write(&mut t, f, Some(Value::float(value))).unwrap();
        fs::create_dir_all(env.presets()).unwrap();
        fs::write(
            env.presets().join(format!("{name}{PRESET_SUFFIX}")),
            preset::export(&t, name).unwrap(),
        )
        .unwrap();
    }

    fn fov(env: &Env, account: &str) -> String {
        current(env, account, &CLOSED)
            .unwrap()
            .into_iter()
            .find(|f| f.id.ends_with("/Camera/FOV"))
            .unwrap()
            .value
    }

    #[test]
    fn accounts_and_current_settings_are_listed() {
        let fx = fixture();
        let a = accounts(&fx.env, &CLOSED).unwrap();
        assert_eq!(a.len(), 1);
        assert!(a[0].usable && a[0].files.len() == 2);
        assert_eq!(a[0].files.iter().filter(|f| f.picked).count(), 1);
        assert!(a[0].last_modified.is_some());
        assert_eq!(
            a[0].camera.as_deref(),
            Some("FOV (default), distance (default)")
        );
        let cur = current(&fx.env, &fx.account, &CLOSED).unwrap();
        assert_eq!(cur.len(), settings::FIELDS.len());
        assert_eq!(fov(&fx.env, &fx.account), "(default)");
        let dist = cur
            .iter()
            .find(|f| f.id.ends_with("/Camera/Distance"))
            .unwrap();
        assert_eq!(dist.default.as_deref(), Some("270"));
        let height = cur
            .iter()
            .find(|f| f.id.ends_with("/Camera/Height"))
            .unwrap();
        assert_eq!(height.default, None);
        assert!(current(&fx.env, "nobody", &CLOSED).is_err());
    }

    #[test]
    fn a_running_or_unknown_game_blocks_everything() {
        let fx = fixture();
        fov_preset(&fx.env, "p", 100.0);
        for s in [GameStatus::Running, GameStatus::Unknown] {
            let st = move || s;
            assert!(accounts(&fx.env, &st).is_err());
            assert!(current(&fx.env, &fx.account, &st).is_err());
            assert!(preview(&fx.env, &fx.account, "p.preset.json", &st).is_err());
            assert!(apply(&fx.env, &fx.account, "p.preset.json", &st).is_err());
        }
        assert_eq!(fov(&fx.env, &fx.account), "(default)");
    }

    #[test]
    fn restore_and_its_preview_refuse_a_running_or_unknown_game() {
        let fx = fixture();
        fov_preset(&fx.env, "wide", 100.0);
        // A backup that really exists: the refusal must come from the game, not from the id.
        let id = apply(&fx.env, &fx.account, "wide.preset.json", &CLOSED)
            .unwrap()
            .backup;
        let before = (snapshot(&fx.dir.0), snapshot(&fx.env.data));
        for s in [GameStatus::Running, GameStatus::Unknown] {
            let st = move || s;
            let closed = err(SaveError::GameNotClosed);
            assert_eq!(restore(&fx.env, &id, &st).unwrap_err(), closed);
            assert_eq!(preview_restore(&fx.env, &id, &st).unwrap_err(), closed);
        }
        assert_eq!((snapshot(&fx.dir.0), snapshot(&fx.env.data)), before);
    }

    /// Replaces the two save files of the fixture with ones that hold unmanaged data.
    fn fill_with_rich_saves(fx: &Fixture) {
        fs::write(fx.dir.saves().join("acc.save"), file_of(&rich_tree(2))).unwrap();
        fs::write(fx.dir.saves().join("acc_2.save"), file_of(&rich_tree(1))).unwrap();
    }

    fn tree_at(path: &Path) -> format::SaveTree {
        format::parse(&crypto::unseal(&fs::read(path).unwrap()).unwrap()).unwrap()
    }

    #[test]
    fn apply_changes_nothing_outside_the_managed_fields() {
        let fx = fixture();
        fill_with_rich_saves(&fx);
        // Every managed field gets a value that is not the default.
        let mut wanted = good_tree(1);
        for f in settings::FIELDS.iter() {
            let v = match f.kind {
                settings::Kind::Float(lo, hi) => Value::float(lo + (hi - lo) * 0.37),
                settings::Kind::Int(lo, hi) => Value::Int(lo + (hi - lo) / 3),
                settings::Kind::Bool => Value::Bool(f.default_value() != Some(Value::Bool(true))),
                settings::Kind::Resolution => Value::Str("1920x1080".into()),
                settings::Kind::Enum(e) => Value::Byte {
                    enum_name: e.into(),
                    value: format::ByteValue::Name("Some_Choice".into()),
                },
                settings::Kind::Bindings => {
                    settings::encode_bindings(&[binding("Jump", "SpaceBar")]).unwrap()
                }
                settings::Kind::StructArray => format::build_struct_array(&[]).unwrap(),
            };
            settings::write(&mut wanted, f, Some(v)).unwrap();
        }
        fs::create_dir_all(fx.env.presets()).unwrap();
        fs::write(
            fx.env.presets().join("all.preset.json"),
            preset::export(&wanted, "all").unwrap(),
        )
        .unwrap();
        let paths = ["acc.save", "acc_2.save"].map(|n| fx.dir.saves().join(n));
        let before = paths.clone().map(|p| tree_at(&p));
        let report = apply(&fx.env, &fx.account, "all.preset.json", &CLOSED).unwrap();
        assert_eq!(report.changed, settings::FIELDS.len());

        for (path, mut old) in paths.iter().zip(before) {
            let mut new = tree_at(path);
            for f in settings::FIELDS.iter() {
                let want = settings::read(&wanted, f).unwrap();
                assert_eq!(settings::read(&new, f).unwrap(), want, "{}", f.path());
                settings::write(&mut old, f, None).unwrap();
                settings::write(&mut new, f, None).unwrap();
            }
            assert_eq!(new, old, "something the app does not manage changed");
        }
    }

    #[test]
    fn a_restore_puts_every_byte_back_and_can_be_undone() {
        let fx = fixture();
        fill_with_rich_saves(&fx);
        fov_preset(&fx.env, "wide", 100.0);
        let original = snapshot(&fx.dir.saves());
        let id = apply(&fx.env, &fx.account, "wide.preset.json", &CLOSED)
            .unwrap()
            .backup;
        let applied = snapshot(&fx.dir.saves());
        assert_ne!(applied, original);
        restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(snapshot(&fx.dir.saves()), original);
        // The restore made its own backup: going back to it gives the applied files again.
        let undo = backups(&fx.env).unwrap().remove(0).id;
        assert_ne!(undo, id);
        restore(&fx.env, &undo, &CLOSED).unwrap();
        assert_eq!(snapshot(&fx.dir.saves()), applied);
    }

    #[test]
    fn preview_apply_backup_and_restore() {
        let fx = fixture();
        fov_preset(&fx.env, "wide", 100.0);
        let list = presets(&fx.env).unwrap();
        assert_eq!(list.len(), 1);
        assert!(list[0].problem.is_none() && list[0].fields == settings::FIELDS.len());

        let rows = preview(&fx.env, &fx.account, "wide.preset.json", &CLOSED).unwrap();
        assert_eq!(rows.len(), 1, "only FOV differs");
        assert_eq!(
            (rows[0].current.as_str(), rows[0].new.as_str()),
            ("(default)", "100")
        );
        assert_eq!(
            fov(&fx.env, &fx.account),
            "(default)",
            "preview writes nothing"
        );

        let report = apply(&fx.env, &fx.account, "wide.preset.json", &CLOSED).unwrap();
        assert_eq!(report.changed, 1);
        assert_eq!(fov(&fx.env, &fx.account), "100");
        // Applying again changes nothing and makes no backup.
        let again = apply(&fx.env, &fx.account, "wide.preset.json", &CLOSED).unwrap();
        assert_eq!(
            again,
            ApplyReport {
                changed: 0,
                backup: String::new()
            }
        );
        assert_eq!(
            backups(&fx.env).unwrap(),
            vec![BackupInfo {
                id: report.backup.clone(),
                files: 2,
                accounts: vec![fx.account.clone()],
            }]
        );

        assert_eq!(restore(&fx.env, &report.backup, &CLOSED).unwrap(), 2);
        assert_eq!(fov(&fx.env, &fx.account), "(default)");
        // Restoring made a backup of the state it replaced.
        assert_eq!(backups(&fx.env).unwrap().len(), 2);
    }

    #[test]
    fn current_settings_can_be_saved_as_a_preset_once() {
        let fx = fixture();
        fov_preset(&fx.env, "wide", 100.0);
        apply(&fx.env, &fx.account, "wide.preset.json", &CLOSED).unwrap();
        let file = save_current_as_preset(&fx.env, &fx.account, "my setup", None, &CLOSED)
            .unwrap()
            .file;
        assert_eq!(file, "my setup.preset.json");
        assert!(save_current_as_preset(&fx.env, &fx.account, "my setup", None, &CLOSED).is_err());
        assert!(
            preview(&fx.env, &fx.account, &file, &CLOSED)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_saved_preset_remembers_its_account_and_never_holds_the_id() {
        let fx = fixture();
        fov_preset(&fx.env, "wide", 100.0);
        let file = save_current_as_preset(&fx.env, &fx.account, "mine", None, &CLOSED)
            .unwrap()
            .file;
        let list = presets(&fx.env).unwrap();
        let by = |f: &str| list.iter().find(|p| p.file == f).unwrap().account.clone();
        assert_eq!(by(&file), Some(fx.account.clone()));
        // A preset that came from elsewhere has no account.
        assert_eq!(by("wide.preset.json"), None);
        // The preset file itself stays free of the account id: it is shared by code.
        let text = fs::read_to_string(fx.env.presets().join(&file)).unwrap();
        assert!(!text.contains(&fx.account));
        // A damaged note file reads as no notes.
        fs::write(fx.env.origins(), b"{ not json").unwrap();
        assert_eq!(presets(&fx.env).unwrap()[0].account, None);
    }

    #[test]
    fn names_from_the_front_are_never_paths() {
        let fx = fixture();
        fov_preset(&fx.env, "ok", 100.0);
        for bad in [
            "../x.preset.json",
            "a/b.preset.json",
            "a\\b.preset.json",
            ".preset.json",
            "x.json",
            "..preset.json",
            "C:\\x.preset.json",
            "a\0b.preset.json",
        ] {
            assert!(
                preview(&fx.env, &fx.account, bad, &CLOSED).is_err(),
                "{bad}"
            );
        }
        for bad in ["", "../x", "a/b", "a\\b", ".hidden", "x\0"] {
            assert!(
                save_current_as_preset(&fx.env, &fx.account, bad, None, &CLOSED).is_err(),
                "{bad:?}"
            );
        }
        for bad in ["", "..", "../x", "a/b", "2026\\x", "abc"] {
            assert!(restore(&fx.env, bad, &CLOSED).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn bad_presets_are_listed_with_their_problem_and_cannot_be_applied() {
        let fx = fixture();
        fs::create_dir_all(fx.env.presets()).unwrap();
        fs::write(fx.env.presets().join("junk.preset.json"), b"not json").unwrap();
        fs::write(
            fx.env.presets().join("big.preset.json"),
            vec![b' '; (MAX_PRESET_BYTES + 10) as usize],
        )
        .unwrap();
        fs::write(fx.env.presets().join("note.txt"), b"x").unwrap();
        let list = presets(&fx.env).unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.iter().all(|p| p.problem.is_some()));
        assert!(apply(&fx.env, &fx.account, "junk.preset.json", &CLOSED).is_err());
        assert!(apply(&fx.env, &fx.account, "big.preset.json", &CLOSED).is_err());
        assert!(apply(&fx.env, &fx.account, "missing.preset.json", &CLOSED).is_err());
        assert_eq!(
            presets(&Env {
                tagame: fx.env.tagame.clone(),
                data: fx.env.data.join("none")
            })
            .unwrap(),
            vec![]
        );
    }

    #[test]
    fn restore_refuses_a_damaged_or_foreign_backup() {
        let fx = fixture();
        fov_preset(&fx.env, "wide", 100.0);
        let id = apply(&fx.env, &fx.account, "wide.preset.json", &CLOSED)
            .unwrap()
            .backup;
        let dir = fx.env.backups().join(&id);
        let live_before = fs::read(fx.dir.saves().join("acc.save")).unwrap();
        // A damaged backup file.
        let mut bad = fs::read(dir.join("acc.save.bak")).unwrap();
        let last = bad.len() - 1;
        bad[last] ^= 1;
        fs::write(dir.join("acc.save.bak"), bad).unwrap();
        assert!(restore(&fx.env, &id, &CLOSED).is_err());
        assert_eq!(
            fs::read(fx.dir.saves().join("acc.save")).unwrap(),
            live_before
        );
        // A backup of a file that is not in the game folder.
        fs::write(dir.join("other.save.bak"), b"x").unwrap();
        fs::remove_file(dir.join("acc.save.bak")).unwrap();
        assert!(restore(&fx.env, &id, &CLOSED).is_err());
        assert_eq!(
            fs::read(fx.dir.saves().join("acc.save")).unwrap(),
            live_before
        );
    }

    /// Applies FOV 100 to the fixture (saves at the default) and returns the backup's id.
    fn applied(fx: &Fixture) -> String {
        fov_preset(&fx.env, "wide", 100.0);
        apply(&fx.env, &fx.account, "wide.preset.json", &CLOSED)
            .unwrap()
            .backup
    }

    fn tree_with_fov(tick: i32, fov: f32) -> format::SaveTree {
        let mut t = good_tree(tick);
        let f = find_field(CAMERA, "/Camera/FOV").unwrap();
        settings::write(&mut t, f, Some(Value::float(fov))).unwrap();
        t
    }

    #[test]
    fn a_restore_brings_back_a_file_the_game_has_removed_since() {
        let fx = fixture();
        let original = snapshot(&fx.dir.saves());
        let id = applied(&fx);
        // The game rotates its file names: the base file disappears.
        fs::remove_file(fx.dir.saves().join("acc.save")).unwrap();
        restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(snapshot(&fx.dir.saves()), original);
    }

    #[test]
    fn a_restore_works_when_every_file_of_the_account_is_gone() {
        let fx = fixture();
        let original = snapshot(&fx.dir.saves());
        let id = applied(&fx);
        for n in ["acc.save", "acc_2.save"] {
            fs::remove_file(fx.dir.saves().join(n)).unwrap();
        }
        restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(snapshot(&fx.dir.saves()), original);
    }

    #[test]
    fn a_restore_is_not_hidden_by_a_newer_file_the_game_added() {
        let fx = fixture();
        let id = applied(&fx);
        let added = fx.dir.saves().join("acc_1.save");
        fs::write(&added, file_of(&tree_with_fov(9, 105.0))).unwrap();
        assert_eq!(fov(&fx.env, &fx.account), "105");
        let added_bytes = fs::read(&added).unwrap();
        restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(fov(&fx.env, &fx.account), "(default)");
        // Whichever file the game reads, it finds the restored settings. None was deleted...
        assert_eq!(
            fs::read(&added).unwrap(),
            fs::read(fx.dir.saves().join("acc.save")).unwrap()
        );
        // ...and the added file is in the new backup, so this can be undone.
        let undo = backups(&fx.env).unwrap().remove(0).id;
        assert_eq!(
            fs::read(fx.env.backups().join(&undo).join("acc_1.save.bak")).unwrap(),
            added_bytes
        );
        restore(&fx.env, &undo, &CLOSED).unwrap();
        assert_eq!(fov(&fx.env, &fx.account), "105");
    }

    #[test]
    fn a_failed_restore_removes_the_file_it_had_created() {
        let fx = fixture();
        let id = applied(&fx);
        // `acc_2.save` (older, written first) is missing; the write of `acc.save` fails.
        fs::remove_file(fx.dir.saves().join("acc_2.save")).unwrap();
        fs::create_dir(fx.dir.saves().join("acc.save.rlsm-new")).unwrap();
        let before = snapshot(&fx.dir.saves());
        let e = restore(&fx.env, &id, &CLOSED).unwrap_err();
        assert!(e.contains("all files were restored"), "{e}");
        assert_eq!(snapshot(&fx.dir.saves()), before);
    }

    fn steam_dir(fx: &Fixture) -> PathBuf {
        let d = fx.dir.0.join("SaveData").join("DBE_Production");
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_restore_goes_to_the_platform_the_backup_came_from() {
        let fx = fixture();
        let original = snapshot(&fx.dir.saves());
        let id = applied(&fx);
        let steam = steam_dir(&fx);
        fs::write(steam.join("acc.save"), file_of(&good_tree(9))).unwrap();
        let steam_before = snapshot(&steam);
        restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(snapshot(&fx.dir.saves()), original);
        assert_eq!(snapshot(&steam), steam_before);
    }

    #[test]
    fn a_steam_backup_never_lands_on_an_epic_account_of_the_same_name() {
        let fx = fixture();
        let steam = steam_dir(&fx);
        fs::write(steam.join("76.save"), file_of(&good_tree(2))).unwrap();
        fov_preset(&fx.env, "wide", 100.0);
        let original = snapshot(&steam);
        let id = apply(&fx.env, "76", "wide.preset.json", &CLOSED)
            .unwrap()
            .backup;
        fs::write(fx.dir.saves().join("76.save"), file_of(&good_tree(9))).unwrap();
        let epic_before = snapshot(&fx.dir.saves());
        restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(snapshot(&steam), original);
        assert_eq!(snapshot(&fx.dir.saves()), epic_before);
    }

    #[test]
    fn an_old_backup_without_a_platform_is_never_guessed() {
        let fx = fixture();
        let id = applied(&fx);
        fs::remove_file(fx.env.backups().join(&id).join(PLATFORM_NOTE)).unwrap();
        fs::write(steam_dir(&fx).join("acc.save"), file_of(&good_tree(9))).unwrap();
        let before = snapshot(&fx.dir.0);
        assert!(restore(&fx.env, &id, &CLOSED).is_err());
        assert_eq!(snapshot(&fx.dir.0), before);
        // On one platform only there is nothing to guess.
        fs::remove_file(steam_dir(&fx).join("acc.save")).unwrap();
        restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(fov(&fx.env, &fx.account), "(default)");
    }

    #[test]
    fn a_backup_that_mixes_accounts_is_refused() {
        let fx = fixture();
        let id = applied(&fx);
        fs::write(
            fx.env.backups().join(&id).join("bob.save.bak"),
            file_of(&good_tree(3)),
        )
        .unwrap();
        let before = snapshot(&fx.dir.0);
        assert!(restore(&fx.env, &id, &CLOSED).is_err());
        assert_eq!(snapshot(&fx.dir.0), before);
    }

    #[test]
    fn a_restore_never_replaces_files_of_an_unknown_version() {
        let fx = fixture();
        let id = applied(&fx);
        let mut newer = good_tree(9);
        newer.header[1] = 35;
        fs::write(fx.dir.saves().join("acc_1.save"), file_of(&newer)).unwrap();
        let before = snapshot(&fx.dir.0);
        assert!(restore(&fx.env, &id, &CLOSED).is_err());
        assert!(preview_restore(&fx.env, &id, &CLOSED).is_err());
        assert_eq!(snapshot(&fx.dir.0), before);
    }

    #[test]
    fn a_restore_of_identical_files_writes_nothing() {
        let fx = fixture();
        let id = applied(&fx);
        restore(&fx.env, &id, &CLOSED).unwrap();
        let count = backups(&fx.env).unwrap().len();
        assert_eq!(restore(&fx.env, &id, &CLOSED).unwrap(), 0);
        assert_eq!(backups(&fx.env).unwrap().len(), count);
    }

    #[test]
    fn a_damaged_live_file_can_be_restored_and_the_preview_says_so() {
        let fx = fixture();
        let original = snapshot(&fx.dir.saves());
        let id = applied(&fx);
        let cut = |name: &str| {
            let path = fx.dir.saves().join(name);
            let bytes = fs::read(&path).unwrap();
            fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
        };
        // One file still reads: the changes come from it.
        cut("acc.save");
        let p = preview_restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!((p.live, p.rows.len()), (LiveFiles::Damaged, 1));
        // None reads: nothing to compare, and still a way back.
        cut("acc_2.save");
        let p = preview_restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!((p.live, p.rows.len()), (LiveFiles::Damaged, 0));
        assert!(!p.identical);
        restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(snapshot(&fx.dir.saves()), original);
    }

    #[test]
    fn the_preview_says_when_the_account_has_no_file_left() {
        let fx = fixture();
        let id = applied(&fx);
        for n in ["acc.save", "acc_2.save"] {
            fs::remove_file(fx.dir.saves().join(n)).unwrap();
        }
        let p = preview_restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(
            (p.live, p.files, p.identical),
            (LiveFiles::Missing, 2, false)
        );
    }

    #[test]
    fn the_preview_compares_with_the_save_in_use() {
        let fx = fixture();
        let id = applied(&fx);
        fs::write(
            fx.dir.saves().join("acc_1.save"),
            file_of(&tree_with_fov(9, 105.0)),
        )
        .unwrap();
        let p = preview_restore(&fx.env, &id, &CLOSED).unwrap();
        assert_eq!(p.rows.len(), 1);
        assert_eq!(p.rows[0].current, "105", "not the 100 of the older file");
        assert_eq!(p.files, 3, "the added file is replaced too");
    }

    #[test]
    fn the_preview_tells_same_settings_from_same_files() {
        let fx = fixture();
        let id = applied(&fx);
        restore(&fx.env, &id, &CLOSED).unwrap();
        let p = preview_restore(&fx.env, &id, &CLOSED).unwrap();
        assert!(p.identical && p.rows.is_empty());
        // The game saved since: our settings are the same, the profile is not.
        let mut played = good_tree(3);
        played.objects[0].props.push(prop("Played", Value::Int(1)));
        fs::write(fx.dir.saves().join("acc.save"), file_of(&played)).unwrap();
        let p = preview_restore(&fx.env, &id, &CLOSED).unwrap();
        assert!(!p.identical && p.rows.is_empty());
    }

    #[test]
    fn preview_restore_lists_what_a_restore_changes() {
        let fx = fixture();
        fov_preset(&fx.env, "wide", 100.0);
        let id = apply(&fx.env, &fx.account, "wide.preset.json", &CLOSED)
            .unwrap()
            .backup;
        let rows = preview_restore(&fx.env, &id, &CLOSED).unwrap().rows;
        assert_eq!(rows.len(), 1);
        assert!(rows[0].id.ends_with("/Camera/FOV"));
        assert_eq!(
            (rows[0].current.as_str(), rows[0].new.as_str()),
            ("100", "(default)")
        );
        assert!(preview_restore(&fx.env, &id, &|| GameStatus::Running).is_err());
        assert!(preview_restore(&fx.env, "../x", &CLOSED).is_err());
        restore(&fx.env, &id, &CLOSED).unwrap();
        let fresh = backups(&fx.env).unwrap();
        let newest = &fresh[0].id;
        assert_eq!(
            preview_restore(&fx.env, newest, &CLOSED)
                .unwrap()
                .rows
                .len(),
            1
        );
        assert_eq!(fov(&fx.env, &fx.account), "(default)");
    }

    /// Writes a preset holding only `cats`, made from a save with the given edits.
    fn category_preset(env: &Env, name: &str, cats: &[Category], edits: &[(&str, &str, Value)]) {
        let mut t = good_tree(1);
        for (class, path, v) in edits {
            let f = find_field(class, path).unwrap();
            settings::write(&mut t, f, Some(v.clone())).unwrap();
        }
        fs::create_dir_all(env.presets()).unwrap();
        fs::write(
            env.presets().join(format!("{name}{PRESET_SUFFIX}")),
            preset::export_categories(&t, name, cats).unwrap(),
        )
        .unwrap();
    }

    fn choice(category: &str, preset: Option<&str>) -> MixChoice {
        MixChoice {
            category: category.into(),
            preset: preset.map(|p| format!("{p}{PRESET_SUFFIX}")),
        }
    }

    fn value_of(env: &Env, account: &str, suffix: &str) -> String {
        current(env, account, &CLOSED)
            .unwrap()
            .into_iter()
            .find(|f| f.id.ends_with(suffix))
            .unwrap()
            .value
    }

    fn mix_fixture() -> Fixture {
        let fx = fixture();
        category_preset(
            &fx.env,
            "cam",
            &[Category::Camera],
            &[(CAMERA, "/Camera/FOV", Value::float(100.0))],
        );
        category_preset(
            &fx.env,
            "vid",
            &[Category::Video],
            &[(VIDEO, "/MaxFPS", Value::Int(144))],
        );
        fx
    }

    #[test]
    fn a_mix_takes_each_category_from_its_preset_with_one_backup() {
        let fx = mix_fixture();
        let picks = [
            choice("camera", Some("cam")),
            choice("video", Some("vid")),
            choice("controller", None),
        ];
        let groups = preview_mix(&fx.env, &fx.account, &picks, &CLOSED).unwrap();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].category, "camera");
        assert_eq!(groups[0].rows.len(), 1);
        assert_eq!(groups[1].category, "video");
        assert!(
            backups(&fx.env).unwrap().is_empty(),
            "a preview writes nothing"
        );

        let report = apply_mix(&fx.env, &fx.account, &picks, &CLOSED).unwrap();
        assert_eq!(report.changed, 2);
        assert_eq!(backups(&fx.env).unwrap().len(), 1);
        assert_eq!(value_of(&fx.env, &fx.account, "/Camera/FOV"), "100");
        assert_eq!(value_of(&fx.env, &fx.account, "/MaxFPS"), "144");
    }

    #[test]
    fn a_category_set_to_keep_is_not_touched() {
        let fx = mix_fixture();
        let picks = [choice("camera", Some("cam")), choice("video", None)];
        apply_mix(&fx.env, &fx.account, &picks, &CLOSED).unwrap();
        assert_eq!(value_of(&fx.env, &fx.account, "/Camera/FOV"), "100");
        assert_eq!(value_of(&fx.env, &fx.account, "/MaxFPS"), "(default)");
    }

    #[test]
    fn a_partial_preset_never_resets_the_categories_it_lacks() {
        let fx = mix_fixture();
        apply_mix(
            &fx.env,
            &fx.account,
            &[choice("video", Some("vid"))],
            &CLOSED,
        )
        .unwrap();
        // The camera-only preset leaves the video setting alone, also when applied whole.
        apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED).unwrap();
        assert_eq!(value_of(&fx.env, &fx.account, "/MaxFPS"), "144");
        // And it cannot be asked for a category it does not hold.
        let err = preview_mix(
            &fx.env,
            &fx.account,
            &[choice("video", Some("cam"))],
            &CLOSED,
        )
        .unwrap_err();
        assert!(err.contains("no Video settings"), "{err}");
        let info = presets(&fx.env).unwrap();
        let cam = info.iter().find(|p| p.file == "cam.preset.json").unwrap();
        assert_eq!(cam.categories.len(), 1);
        assert_eq!(cam.categories[0].category, "camera");
    }

    #[test]
    fn an_old_full_preset_holds_every_category() {
        let fx = fixture();
        let mut doc: serde_json::Value =
            serde_json::from_str(&preset::export(&good_tree(1), "old").unwrap()).unwrap();
        doc.as_object_mut().unwrap().remove("categories");
        fs::create_dir_all(fx.env.presets()).unwrap();
        fs::write(
            fx.env.presets().join("old.preset.json"),
            serde_json::to_string(&doc).unwrap(),
        )
        .unwrap();
        let info = presets(&fx.env).unwrap();
        assert_eq!(info[0].problem, None);
        assert_eq!(info[0].categories.len(), category::ALL.len());
        assert_eq!(info[0].fields, settings::FIELDS.len());
        // Any category can be taken from it.
        let picks = [
            choice("gameplay", Some("old")),
            choice("camera", Some("old")),
        ];
        assert!(preview_mix(&fx.env, &fx.account, &picks, &CLOSED).is_ok());
    }

    #[test]
    fn a_mix_is_refused_while_the_game_runs_and_writes_nothing() {
        let fx = mix_fixture();
        let picks = [choice("camera", Some("cam"))];
        let before = fs::read(fx.dir.saves().join("acc.save")).unwrap();
        for status in [GameStatus::Running, GameStatus::Unknown] {
            assert!(preview_mix(&fx.env, &fx.account, &picks, &|| status).is_err());
            assert!(apply_mix(&fx.env, &fx.account, &picks, &|| status).is_err());
        }
        assert_eq!(fs::read(fx.dir.saves().join("acc.save")).unwrap(), before);
        assert!(backups(&fx.env).unwrap().is_empty());
    }

    #[test]
    fn a_mix_that_changes_nothing_writes_nothing() {
        let fx = mix_fixture();
        apply_mix(
            &fx.env,
            &fx.account,
            &[choice("camera", Some("cam"))],
            &CLOSED,
        )
        .unwrap();
        let backups_before = backups(&fx.env).unwrap().len();
        let files: Vec<_> = ["acc.save", "acc_2.save"]
            .iter()
            .map(|n| fs::read(fx.dir.saves().join(n)).unwrap())
            .collect();
        let again = apply_mix(
            &fx.env,
            &fx.account,
            &[choice("camera", Some("cam"))],
            &CLOSED,
        )
        .unwrap();
        assert_eq!((again.changed, again.backup.as_str()), (0, ""));
        assert_eq!(backups(&fx.env).unwrap().len(), backups_before);
        for (n, old) in ["acc.save", "acc_2.save"].iter().zip(files) {
            assert_eq!(fs::read(fx.dir.saves().join(n)).unwrap(), old);
        }
        let all_keep = [choice("camera", None), choice("video", None)];
        assert_eq!(
            apply_mix(&fx.env, &fx.account, &all_keep, &CLOSED)
                .unwrap()
                .changed,
            0
        );
    }

    #[test]
    fn bad_mixes_are_refused() {
        let fx = mix_fixture();
        let twice = [choice("camera", Some("cam")), choice("camera", None)];
        assert!(preview_mix(&fx.env, &fx.account, &twice, &CLOSED).is_err());
        assert!(preview_mix(&fx.env, &fx.account, &[choice("sound", None)], &CLOSED).is_err());
        let path = MixChoice {
            category: "camera".into(),
            preset: Some("../cam.preset.json".into()),
        };
        assert!(preview_mix(&fx.env, &fx.account, &[path], &CLOSED).is_err());
        assert!(
            preview_mix(
                &fx.env,
                &fx.account,
                &[choice("camera", Some("missing"))],
                &CLOSED
            )
            .is_err()
        );
    }

    #[test]
    fn current_settings_can_be_saved_by_category() {
        let fx = fixture();
        let some = ["controller".to_string(), "gameplay".to_string()];
        let saved =
            save_current_as_preset(&fx.env, &fx.account, "pad", Some(&some), &CLOSED).unwrap();
        let info = presets(&fx.env).unwrap();
        let p = info.iter().find(|p| p.file == saved.file).unwrap();
        let ids: Vec<_> = p.categories.iter().map(|c| c.category).collect();
        assert_eq!(ids, ["controller", "gameplay"]);
        assert!(save_current_as_preset(&fx.env, &fx.account, "none", Some(&[]), &CLOSED).is_err());
        let bogus = ["sound".to_string()];
        assert!(
            save_current_as_preset(&fx.env, &fx.account, "bogus", Some(&bogus), &CLOSED).is_err()
        );
    }

    fn binding(action: &str, key: &str) -> settings::Binding {
        settings::Binding {
            action: action.into(),
            key: key.into(),
            axis_sign: "AxisSign_None".into(),
            press_type: "BPT_Normal".into(),
            remappable: "Remappable_All".into(),
            speed: 0,
            required: false,
        }
    }

    fn binds_preset(env: &Env, name: &str, list: &[(&str, &str)]) {
        let list: Vec<_> = list.iter().map(|(a, k)| binding(a, k)).collect();
        category_preset(
            env,
            name,
            &[Category::KeyboardMouse],
            &[(
                settings::PC,
                "/PCBindings",
                settings::encode_bindings(&list).unwrap(),
            )],
        );
    }

    #[test]
    fn bindings_are_read_from_the_current_file_only() {
        let fx = fixture();
        let empty = bindings(&fx.env, &fx.account, &CLOSED).unwrap();
        assert!(empty.keyboard.is_empty() && empty.controller.is_empty());
        binds_preset(&fx.env, "k", &[("SteerLeft", "Q"), ("Jump", "SpaceBar")]);
        apply(&fx.env, &fx.account, "k.preset.json", &CLOSED).unwrap();
        let v = bindings(&fx.env, &fx.account, &CLOSED).unwrap();
        assert_eq!(v.keyboard.len(), 2);
        assert_eq!(v.keyboard[0].action_label, "Steer left");
        assert_eq!(v.keyboard[0].key, "Q");
        assert!(bindings(&fx.env, "nobody", &CLOSED).is_err());
        let running: Status<'_> = &|| GameStatus::Running;
        assert!(bindings(&fx.env, &fx.account, running).is_err());
    }

    #[test]
    fn previews_list_binding_changes_one_by_one() {
        let fx = fixture();
        binds_preset(
            &fx.env,
            "old",
            &[
                ("SteerLeft", "Q"),
                ("SteerRight", "D"),
                ("Jump", "SpaceBar"),
            ],
        );
        binds_preset(&fx.env, "new", &[("SteerRight", "D"), ("Jump", "SpaceBar")]);
        let keyboard = |p: &str| [choice("keyboard-mouse", Some(p))];
        apply_mix(&fx.env, &fx.account, &keyboard("old"), &CLOSED).unwrap();

        // Mix preview: "Steer left: Q -> none", not "3 bindings -> 2 bindings".
        let g = preview_mix(&fx.env, &fx.account, &keyboard("new"), &CLOSED).unwrap();
        assert_eq!(g[0].rows.len(), 1, "{:?}", g[0].rows);
        let row = &g[0].rows[0];
        assert_eq!(row.label.as_deref(), Some("Steer left"));
        assert_eq!((row.current.as_str(), row.new.as_str()), ("Q", "Default"));
        // The same through the single-preset preview.
        let rows = preview(&fx.env, &fx.account, "new.preset.json", &CLOSED).unwrap();
        assert_eq!(rows[0].label.as_deref(), Some("Steer left"));

        // And through a restore preview: apply "new", then look at going back.
        let id = apply(&fx.env, &fx.account, "new.preset.json", &CLOSED)
            .unwrap()
            .backup;
        let back = preview_restore(&fx.env, &id, &CLOSED).unwrap().rows;
        assert_eq!(back.len(), 1, "{back:?}");
        assert_eq!(back[0].label.as_deref(), Some("Steer left"));
        assert_eq!(
            (back[0].current.as_str(), back[0].new.as_str()),
            ("Default", "Q")
        );
    }

    #[test]
    fn a_mix_says_when_a_preset_is_older_than_the_game_files() {
        let fx = mix_fixture();
        let file = fx.env.presets().join("cam.preset.json");
        let set = |when: std::time::SystemTime| {
            fs::File::options()
                .write(true)
                .open(&file)
                .unwrap()
                .set_modified(when)
                .unwrap();
        };
        let picks = [choice("camera", Some("cam"))];
        let day = std::time::Duration::from_secs(86_400);
        set(std::time::SystemTime::now() - 30 * day);
        let g = preview_mix(&fx.env, &fx.account, &picks, &CLOSED).unwrap();
        assert!(g[0].older_than_game);
        assert!(g[0].saved.is_some());
        set(std::time::SystemTime::now() + day);
        let g = preview_mix(&fx.env, &fx.account, &picks, &CLOSED).unwrap();
        assert!(!g[0].older_than_game);
    }

    #[test]
    fn windows_device_names_and_odd_endings_are_not_preset_names() {
        let fx = fixture();
        // Refused whatever way they arrive (the save path trims the typed name first).
        for bad in [
            "nul", "CON", "com1", "Lpt9", "aux", "prn", "nul.x", "a.", ".a", "",
        ] {
            assert!(
                save_current_as_preset(&fx.env, &fx.account, bad, None, &CLOSED).is_err(),
                "{bad:?} was accepted"
            );
        }
        // As a file name from the front, spaces at the ends are refused too.
        for bad in [
            "nul",
            "con ",
            "a ",
            " a",
            "a.",
            ".a",
            "",
            "COM1.backup",
            "x/y",
            "x\\y",
        ] {
            assert!(
                check_preset_file(&format!("{bad}{PRESET_SUFFIX}")).is_err(),
                "{bad:?}"
            );
        }
        for fine in ["console", "com10", "my.setup", "a b", "x-1_2"] {
            assert!(
                check_preset_file(&format!("{fine}{PRESET_SUFFIX}")).is_ok(),
                "{fine:?}"
            );
        }
    }

    #[test]
    fn account_names_from_the_front_are_never_paths() {
        let fx = mix_fixture();
        let long = "a".repeat(10_000);
        for acct in [
            "",
            "..",
            "../x",
            "a\\b",
            "a\0b",
            "C:\\Windows",
            long.as_str(),
        ] {
            assert!(current(&fx.env, acct, &CLOSED).is_err());
            assert!(preview(&fx.env, acct, "cam.preset.json", &CLOSED).is_err());
            assert!(apply(&fx.env, acct, "cam.preset.json", &CLOSED).is_err());
            assert!(preview_mix(&fx.env, acct, &[choice("camera", Some("cam"))], &CLOSED).is_err());
            assert!(apply_mix(&fx.env, acct, &[choice("camera", Some("cam"))], &CLOSED).is_err());
            assert!(save_current_as_preset(&fx.env, acct, "x", None, &CLOSED).is_err());
        }
        assert!(backups(&fx.env).unwrap().is_empty());
    }

    #[test]
    fn backup_ids_from_the_front_are_never_paths() {
        let fx = mix_fixture();
        for id in [
            "",
            "..",
            "../x",
            "a/b",
            "a\\b",
            "1234567890123456789012345678901234567890-1",
            "C:",
            "2026 12",
        ] {
            assert!(preview_restore(&fx.env, id, &CLOSED).is_err(), "{id:?}");
            assert!(restore(&fx.env, id, &CLOSED).is_err(), "{id:?}");
        }
    }

    #[test]
    fn a_hostile_preset_file_is_listed_with_a_problem_and_never_applied() {
        let fx = mix_fixture();
        let dir = fx.env.presets();
        let big = vec![b' '; (MAX_PRESET_BYTES as usize) + 10];
        let files: [(&str, Vec<u8>); 6] = [
            ("huge", big),
            ("array", b"[1,2,3]".to_vec()),
            ("fields-text", br#"{"format":"x","fields":"nope"}"#.to_vec()),
            ("deep", [vec![b'['; 5000], vec![b']'; 5000]].concat()),
            ("binary", vec![0xff, 0xfe, 0x00, 0x01]),
            ("empty", Vec::new()),
        ];
        for (name, bytes) in &files {
            fs::write(dir.join(format!("{name}{PRESET_SUFFIX}")), bytes).unwrap();
        }
        let before = fs::read(fx.dir.saves().join("acc.save")).unwrap();
        let list = presets(&fx.env).unwrap();
        for (name, _) in &files {
            let p = list
                .iter()
                .find(|p| p.file == format!("{name}{PRESET_SUFFIX}"))
                .unwrap();
            assert!(p.problem.is_some(), "{name} was accepted");
            assert!(
                apply(&fx.env, &fx.account, &p.file, &CLOSED).is_err(),
                "{name}"
            );
            let pick = MixChoice {
                category: "camera".into(),
                preset: Some(p.file.clone()),
            };
            assert!(
                apply_mix(&fx.env, &fx.account, &[pick], &CLOSED).is_err(),
                "{name}"
            );
        }
        assert_eq!(fs::read(fx.dir.saves().join("acc.save")).unwrap(), before);
        assert!(backups(&fx.env).unwrap().is_empty());
        // The good ones are still listed and usable.
        assert!(
            list.iter()
                .any(|p| p.file == "cam.preset.json" && p.problem.is_none())
        );
    }

    #[test]
    fn extra_keys_in_a_preset_are_ignored_not_executed() {
        let fx = mix_fixture();
        let path = fx.env.presets().join("cam.preset.json");
        let mut doc: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        doc["script"] = "rm -rf /".into();
        doc["fields"][0]["comment"] = "hi".into();
        fs::write(&path, serde_json::to_vec(&doc).unwrap()).unwrap();
        let info = presets(&fx.env).unwrap();
        assert!(
            info.iter()
                .find(|p| p.file == "cam.preset.json")
                .unwrap()
                .problem
                .is_none()
        );
    }

    #[test]
    fn a_mix_leaves_both_files_consistent_and_nothing_else_behind() {
        let fx = mix_fixture();
        let names = |d: &Path| {
            let mut v: Vec<String> = fs::read_dir(d)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            v.sort();
            v
        };
        let files_before = names(&fx.dir.saves());
        let ticks = |fx: &Fixture| -> Vec<Option<i64>> {
            accounts(&fx.env, &CLOSED).unwrap()[0]
                .files
                .iter()
                .map(|f| f.tick)
                .collect()
        };
        let ticks_before = ticks(&fx);
        let picks = [choice("camera", Some("cam")), choice("video", Some("vid"))];
        apply_mix(&fx.env, &fx.account, &picks, &CLOSED).unwrap();
        // Same file names, no temp leftovers, same save ticks.
        assert_eq!(names(&fx.dir.saves()), files_before);
        assert_eq!(ticks(&fx), ticks_before);
        // Both files of the group hold the new values.
        for n in ["acc.save", "acc_2.save"] {
            let bytes = fs::read(fx.dir.saves().join(n)).unwrap();
            let tree =
                crate::save::format::parse(&crate::save::crypto::unseal(&bytes).unwrap()).unwrap();
            let fov = settings::read(&tree, find_field(CAMERA, "/Camera/FOV").unwrap()).unwrap();
            let fps = settings::read(&tree, find_field(VIDEO, "/MaxFPS").unwrap()).unwrap();
            assert_eq!(fov, Some(Value::float(100.0)), "{n}");
            assert_eq!(fps, Some(Value::Int(144)), "{n}");
        }
        // Exactly one backup, holding both original files.
        let b = backups(&fx.env).unwrap();
        assert_eq!((b.len(), b[0].files), (1, 2));
    }

    #[test]
    fn a_pro_camera_becomes_a_camera_only_preset_and_keeps_the_rest_of_your_camera() {
        let fx = mix_fixture();
        let before = current(&fx.env, &fx.account, &CLOSED).unwrap();
        // The comparison lists the player's values next to yours and writes nothing.
        let rows = pro_camera_compare(&fx.env, &fx.account, ".limbo", &CLOSED).unwrap();
        assert_eq!(rows.len(), 7);
        assert!(rows.iter().any(|r| r.label == "Height" && r.pro == "110"));
        assert_eq!(current(&fx.env, &fx.account, &CLOSED).unwrap(), before);
        assert!(backups(&fx.env).unwrap().is_empty());

        let saved = pro_to_preset(&fx.env, &fx.account, ".limbo", "limbo", &CLOSED).unwrap();
        assert_eq!(saved.file, "limbo.preset.json");
        let info = presets(&fx.env).unwrap();
        let p = info.iter().find(|p| p.file == saved.file).unwrap();
        assert!(p.problem.is_none());
        assert_eq!(
            p.categories.iter().map(|c| c.category).collect::<Vec<_>>(),
            ["camera"]
        );
        // Only Camera is held; nothing else can be reset to default by it.
        let g = preview_mix(
            &fx.env,
            &fx.account,
            &[choice("camera", Some("limbo"))],
            &CLOSED,
        )
        .unwrap();
        assert!(
            g[0].rows
                .iter()
                .all(|r| r.id.contains("ProfileCameraSave_TA"))
        );
        assert!(
            g[0].rows
                .iter()
                .any(|r| r.label.is_none() && r.id.ends_with("/Camera/Height"))
        );
        // Free cam settings that the player does not list stay as in the game.
        assert!(
            g[0].rows
                .iter()
                .all(|r| !r.id.contains("FreeLook") && !r.id.contains("CameraAccel"))
        );
        // Applying it through the usual guarded path changes only those camera settings.
        apply_mix(
            &fx.env,
            &fx.account,
            &[choice("camera", Some("limbo"))],
            &CLOSED,
        )
        .unwrap();
        let after = current(&fx.env, &fx.account, &CLOSED).unwrap();
        for (b, a) in before.iter().zip(&after) {
            if !b.id.contains("/Camera/")
                || b.id.contains("CameraKBM")
                || b.id.contains("CameraController")
            {
                assert_eq!(b, a, "{} changed", b.id);
            }
        }
        let h = after
            .iter()
            .find(|f| {
                f.id.ends_with("TAGame.ProfileCameraSave_TA/Camera/Height")
                    || f.id.ends_with("/Camera/Height")
            })
            .unwrap();
        assert_eq!(h.value, "110");
    }

    #[test]
    fn pro_copies_refuse_bad_requests_and_write_nothing() {
        let fx = mix_fixture();
        let before = fs::read(fx.dir.saves().join("acc.save")).unwrap();
        for (acct, id, name) in [
            (fx.account.as_str(), "no such player", "x"),
            (fx.account.as_str(), ".limbo", "nul"),
            (fx.account.as_str(), ".limbo", "../x"),
            (fx.account.as_str(), ".limbo", ""),
            ("../x", ".limbo", "x"),
        ] {
            assert!(
                pro_to_preset(&fx.env, acct, id, name, &CLOSED).is_err(),
                "{id} {name}"
            );
        }
        pro_to_preset(&fx.env, &fx.account, ".limbo", "limbo", &CLOSED).unwrap();
        // Never over an existing file.
        assert!(pro_to_preset(&fx.env, &fx.account, ".limbo", "limbo", &CLOSED).is_err());
        // With the game running, nothing is read or written.
        let running = || GameStatus::Running;
        assert!(pro_to_preset(&fx.env, &fx.account, ".limbo", "other", &running).is_err());
        assert!(pro_camera_compare(&fx.env, &fx.account, ".limbo", &running).is_err());
        assert!(!fx.env.presets().join("other.preset.json").exists());
        assert_eq!(fs::read(fx.dir.saves().join("acc.save")).unwrap(), before);
    }

    #[test]
    fn a_preset_goes_out_as_a_code_and_comes_back_as_the_same_preset() {
        let fx = mix_fixture();
        // Save the whole game state as a preset first, so every category is there.
        save_current_as_preset(&fx.env, &fx.account, "all", None, &CLOSED).unwrap();
        let out = share_code(&fx.env, "all.preset.json", None).unwrap();
        assert!(out.code.starts_with("RLSM1-") && out.chars == out.code.len());
        assert_eq!(out.categories.len(), 5);

        let review = import_check(&out.code).unwrap();
        assert_eq!(review.categories, out.categories);
        assert!(review.clamped.is_empty());

        let saved = import_save(&fx.env, &out.code, "from-friend").unwrap();
        assert_eq!(saved.file, "from-friend.preset.json");
        let list = presets(&fx.env).unwrap();
        let back = list.iter().find(|p| p.file == saved.file).unwrap();
        assert!(back.problem.is_none());
        assert_eq!(back.categories, out.categories);
        // Same values: the same code again from the imported file.
        assert_eq!(
            share_code(&fx.env, &saved.file, None).unwrap().code,
            out.code
        );
        // Importing never applies and never makes a backup.
        assert!(backups(&fx.env).unwrap().is_empty());
        // And it goes through the usual preview.
        assert!(
            preview(&fx.env, &fx.account, &saved.file, &CLOSED)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_code_can_hold_only_some_categories() {
        let fx = mix_fixture();
        save_current_as_preset(&fx.env, &fx.account, "all", None, &CLOSED).unwrap();
        let ids = ["camera".to_string(), "video".to_string()];
        let out = share_code(&fx.env, "all.preset.json", Some(&ids)).unwrap();
        assert_eq!(
            out.categories
                .iter()
                .map(|c| c.category)
                .collect::<Vec<_>>(),
            ["camera", "video"]
        );
        let saved = import_save(&fx.env, &out.code, "two").unwrap();
        let info = presets(&fx.env).unwrap();
        let p = info.iter().find(|p| p.file == saved.file).unwrap();
        assert_eq!(p.categories.len(), 2);
        // A category the preset does not hold, an unknown one and none are refused.
        for bad in [
            vec!["controller".to_string()],
            vec!["nope".to_string()],
            vec![],
        ] {
            assert!(
                share_code(&fx.env, "cam.preset.json", Some(&bad)).is_err(),
                "{bad:?}"
            );
        }
        assert!(share_code(&fx.env, "../x.preset.json", None).is_err());
        assert!(share_code(&fx.env, "missing.preset.json", None).is_err());
    }

    #[test]
    fn hostile_codes_write_nothing() {
        let fx = mix_fixture();
        let before: Vec<_> = fs::read_dir(fx.env.presets())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        let good = share_code(&fx.env, "cam.preset.json", None).unwrap().code;
        let flipped = {
            let mut c: Vec<char> = good.chars().collect();
            c[12] = if c[12] == '7' { '8' } else { '7' };
            c.into_iter().collect::<String>()
        };
        for code in [
            "",
            "RLSM1-",
            "RLSM9-0000",
            "{}",
            &"Z".repeat(100_000),
            &good[..good.len() - 5],
            &flipped,
        ] {
            assert!(import_check(code).is_err(), "{code:.20}");
            assert!(import_save(&fx.env, code, "x").is_err(), "{code:.20}");
        }
        // Bad names with a good code; and never over an existing file.
        for name in ["", "nul", "../x", "a/b", "con.x", " "] {
            assert!(import_save(&fx.env, &good, name).is_err(), "{name:?}");
        }
        import_save(&fx.env, &good, "one").unwrap();
        assert!(import_save(&fx.env, &good, "one").is_err());
        let after: Vec<_> = fs::read_dir(fx.env.presets())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(after.len(), before.len() + 1);
        assert!(backups(&fx.env).unwrap().is_empty());
    }

    // ---- bug hunt (phase 6): each scenario must fail closed and leave every file as it was

    /// Every file under `dir`, by relative name, with its bytes.
    fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            let mut entries: Vec<_> = fs::read_dir(dir)
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect();
            entries.sort();
            for p in entries {
                if p.is_dir() {
                    walk(&p, base, out);
                } else {
                    let name = p.strip_prefix(base).unwrap().display().to_string();
                    out.push((name, fs::read(&p).unwrap()));
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, dir, &mut out);
        out
    }

    fn newest_save(fx: &Fixture) -> PathBuf {
        fx.dir.saves().join("acc.save")
    }

    fn no_leftovers(fx: &Fixture) {
        for (name, _) in snapshot(&fx.dir.0) {
            assert!(!name.ends_with(".rlsm-new"), "{name}");
        }
    }

    #[test]
    fn a_read_only_save_file_stops_the_write_and_restores_the_first_one() {
        let fx = mix_fixture();
        let before = snapshot(&fx.dir.0);
        let path = newest_save(&fx);
        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&path, perms.clone()).unwrap();
        let r = apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED);
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(&path, perms).unwrap();
        if cfg!(windows) {
            // Replacing a read-only file is refused on Windows; the older file was written first
            // and must have been put back.
            assert!(r.is_err());
            assert_eq!(snapshot(&fx.dir.0), before);
            no_leftovers(&fx);
            // Not wedged: with the file writable again, the same apply works.
            assert_eq!(
                apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED)
                    .unwrap()
                    .changed,
                1
            );
        }
    }

    #[test]
    fn a_locked_save_file_is_never_half_written() {
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let fx = mix_fixture();
            let before = snapshot(&fx.dir.0);
            // Another program holds the file with no sharing at all.
            let held = fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(newest_save(&fx))
                .unwrap();
            assert!(apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED).is_err());
            assert!(current(&fx.env, &fx.account, &CLOSED).is_err());
            drop(held);
            assert_eq!(snapshot(&fx.dir.0), before);
            no_leftovers(&fx);
        }
    }

    #[test]
    fn a_write_error_on_the_second_file_restores_the_first() {
        let fx = mix_fixture();
        let before = snapshot(&fx.dir.0);
        // A folder where the temporary file must go makes creating it fail, like a full disk would.
        let blocker = fx.dir.saves().join("acc.save.rlsm-new");
        fs::create_dir(&blocker).unwrap();
        let e = apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED).unwrap_err();
        assert!(!e.is_empty());
        fs::remove_dir(&blocker).unwrap();
        assert_eq!(
            snapshot(&fx.dir.0)
                .iter()
                .filter(|(n, _)| n.ends_with(".save"))
                .count(),
            2
        );
        for (name, bytes) in &before {
            if name.ends_with(".save") {
                let now =
                    fs::read(fx.dir.saves().join(Path::new(name).file_name().unwrap())).unwrap();
                assert_eq!(&now, bytes, "{name}");
            }
        }
        no_leftovers(&fx);
    }

    #[test]
    fn a_backup_folder_that_cannot_be_made_stops_before_any_write() {
        let fx = mix_fixture();
        // `backups` is a file: no backup can be made, so nothing may be written.
        fs::create_dir_all(&fx.env.data).unwrap();
        fs::write(fx.env.backups(), b"not a folder").unwrap();
        let saves = |fx: &Fixture| snapshot(&fx.dir.saves());
        let before = saves(&fx);
        assert!(apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED).is_err());
        assert!(
            apply_mix(
                &fx.env,
                &fx.account,
                &[choice("camera", Some("cam"))],
                &CLOSED
            )
            .is_err()
        );
        assert_eq!(saves(&fx), before);
    }

    #[test]
    fn a_missing_or_unwritable_presets_folder_is_an_error_not_a_panic() {
        let fx = mix_fixture();
        fs::remove_dir_all(fx.env.presets()).unwrap();
        fs::write(fx.env.presets(), b"a file where the folder should be").unwrap();
        assert!(save_current_as_preset(&fx.env, &fx.account, "x", None, &CLOSED).is_err());
        assert!(presets(&fx.env).is_ok());
        assert!(share_code(&fx.env, "x.preset.json", None).is_err());
    }

    #[test]
    fn two_accounts_never_touch_each_other() {
        let fx = mix_fixture();
        for name in ["bob.save", "bob_2.save"] {
            fs::write(fx.dir.saves().join(name), file_of(&good_tree(5))).unwrap();
        }
        let list = accounts(&fx.env, &CLOSED).unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.iter().all(|a| a.usable));
        let bob = |fx: &Fixture| {
            ["bob.save", "bob_2.save"].map(|n| fs::read(fx.dir.saves().join(n)).unwrap())
        };
        let bob_before = bob(&fx);
        apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED).unwrap();
        assert_eq!(
            bob(&fx),
            bob_before,
            "applying to one account left the other alone"
        );
        assert_eq!(fov(&fx.env, &fx.account), "100");
        assert_eq!(fov(&fx.env, "bob"), "(default)");
        // And the other way round, with the first account's files as the reference.
        let acc_before = snapshot(&fx.dir.saves())
            .into_iter()
            .filter(|(n, _)| n.starts_with("acc"))
            .collect::<Vec<_>>();
        apply(&fx.env, "bob", "cam.preset.json", &CLOSED).unwrap();
        let acc_after = snapshot(&fx.dir.saves())
            .into_iter()
            .filter(|(n, _)| n.starts_with("acc"))
            .collect::<Vec<_>>();
        assert_eq!(acc_after, acc_before);
        assert_eq!(fov(&fx.env, "bob"), "100");
    }

    #[test]
    fn every_account_says_when_it_was_used_and_a_refused_one_says_why() {
        let fx = mix_fixture();
        let steam = fx.dir.0.join("SaveData").join("DBE_Production");
        fs::create_dir_all(&steam).unwrap();
        fs::write(steam.join("old.save"), b"not a save we know").unwrap();
        let list = accounts(&fx.env, &CLOSED).unwrap();
        assert!(list.len() >= 2);
        for a in &list {
            assert!(a.last_modified.is_some(), "every account has a time");
            assert_eq!(a.camera.is_some(), a.usable);
            assert!(!a.note.is_empty());
        }
        assert!(list.iter().any(|a| !a.usable));
    }

    #[test]
    fn an_account_name_on_two_platforms_is_never_guessed() {
        let fx = mix_fixture();
        let steam = fx.dir.0.join("SaveData").join("DBE_Production");
        fs::create_dir_all(&steam).unwrap();
        fs::write(steam.join("acc.save"), file_of(&good_tree(9))).unwrap();
        let before = snapshot(&fx.dir.0);
        assert!(apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED).is_err());
        assert!(current(&fx.env, &fx.account, &CLOSED).is_err());
        assert_eq!(snapshot(&fx.dir.0), before);
    }

    #[test]
    fn an_unverified_steam_layout_is_refused_or_ignored() {
        let fx = mix_fixture();
        let steam = fx.dir.0.join("SaveData").join("DBE_Production");
        fs::create_dir_all(&steam).unwrap();
        // A file the game never wrote (garbage), one with an odd name, and a folder named like a save.
        fs::write(
            steam.join("76561198000000000.save"),
            b"definitely not a save",
        )
        .unwrap();
        fs::write(steam.join("notes.txt"), b"hello").unwrap();
        fs::write(steam.join("some account.save"), file_of(&good_tree(1))).unwrap();
        fs::create_dir(steam.join("folder.save")).unwrap();
        let before = snapshot(&fx.dir.0);
        let list = accounts(&fx.env, &CLOSED).unwrap();
        let s = list
            .iter()
            .find(|a| a.platform == "steam")
            .expect("listed, but refused");
        assert!(!s.usable && !s.note.is_empty());
        assert_eq!(
            list.iter().filter(|a| a.platform == "steam").count(),
            1,
            "odd names and folders are not accounts"
        );
        assert!(apply(&fx.env, &s.account, "cam.preset.json", &CLOSED).is_err());
        assert!(bindings(&fx.env, &s.account, &CLOSED).is_err());
        assert_eq!(snapshot(&fx.dir.0), before);
        // The Epic account next to it still works.
        assert_eq!(
            apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED)
                .unwrap()
                .changed,
            1
        );
    }

    /// Documents folder like a redirected OneDrive one: spaces, accents, non-Latin letters and a path
    /// well past the classic 260-character limit.
    fn odd_env(pad: usize) -> (TempDir, TempDir, Env, String) {
        let root = TempDir::new();
        let mut docs = root
            .0
            .join("OneDrive \u{2013} Soci\u{e9}t\u{e9} d\u{e9}mo")
            .join("Documents \u{65e5}\u{672c}\u{8a9e} \u{fc}");
        for i in 0..pad {
            docs = docs.join(format!("dossier-{i:02}-{}", "x".repeat(40)));
        }
        let env = Env::from_documents(&docs);
        let td = TempDir(env.tagame.clone());
        let g = write_group(
            &td,
            &[("acc.save", good_tree(2)), ("acc_2.save", good_tree(1))],
        );
        (root, td, env, g.account)
    }

    #[test]
    fn accents_spaces_and_unicode_in_the_documents_path_work() {
        let (_root, _td, env, account) = odd_env(0);
        let list = accounts(&env, &CLOSED).unwrap();
        assert!(list.iter().all(|a| a.usable));
        save_current_as_preset(&env, &account, "my preset", None, &CLOSED).unwrap();
        assert_eq!(presets(&env).unwrap().len(), 1);
        let out = share_code(&env, "my preset.preset.json", None).unwrap();
        import_save(&env, &out.code, "copy two").unwrap();
        assert_eq!(presets(&env).unwrap().len(), 2);
        assert_eq!(
            apply(&env, &account, "copy two.preset.json", &CLOSED)
                .unwrap()
                .changed,
            0
        );
    }

    #[test]
    fn a_path_over_260_characters_still_applies_and_restores() {
        let (_root, td, env, account) = odd_env(8);
        assert!(env.tagame.display().to_string().len() > 300);
        let mut t = good_tree(3);
        settings::write(
            &mut t,
            find_field(CAMERA, "/Camera/FOV").unwrap(),
            Some(Value::float(90.0)),
        )
        .unwrap();
        fs::create_dir_all(env.presets()).unwrap();
        fs::write(
            env.presets().join("fov.preset.json"),
            preset::export_categories(&t, "fov", &[Category::Camera]).unwrap(),
        )
        .unwrap();
        let r = apply(&env, &account, "fov.preset.json", &CLOSED).unwrap();
        assert_eq!(r.changed, 1);
        assert_eq!(fov(&env, &account), "90");
        restore(&env, &r.backup, &CLOSED).unwrap();
        assert_eq!(fov(&env, &account), "(default)");
        no_leftovers_in(&td.0);
    }

    fn no_leftovers_in(dir: &Path) {
        for (name, _) in snapshot(dir) {
            assert!(!name.ends_with(".rlsm-new"), "{name}");
        }
    }

    #[test]
    fn accented_or_odd_preset_names_are_refused_with_a_message_not_written() {
        let fx = mix_fixture();
        for name in [
            "R\u{e9}glage",
            "\u{65e5}\u{672c}",
            "a\u{0}b",
            "a:b",
            "a\u{202e}b",
            "a/b",
            "a\\b",
            "caf\u{e9} 2v2",
            &"x".repeat(81),
        ] {
            assert!(
                save_current_as_preset(&fx.env, &fx.account, name, None, &CLOSED).is_err(),
                "{name:?}"
            );
            assert!(
                import_save(
                    &fx.env,
                    &share_code(&fx.env, "cam.preset.json", None).unwrap().code,
                    name
                )
                .is_err(),
                "{name:?}"
            );
        }
        let names: Vec<_> = fs::read_dir(fx.env.presets())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        assert!(
            names
                .iter()
                .all(|n| n == "cam.preset.json" || n == "vid.preset.json"),
            "{names:?}"
        );
    }

    #[test]
    fn a_truncated_or_damaged_save_is_listed_as_unusable_and_never_written() {
        for cut in [0usize, 1, 10, 100] {
            let fx = mix_fixture();
            let path = newest_save(&fx);
            let bytes = fs::read(&path).unwrap();
            fs::write(&path, &bytes[..cut.min(bytes.len().saturating_sub(1))]).unwrap();
            let before = snapshot(&fx.dir.0);
            let list = accounts(&fx.env, &CLOSED).unwrap();
            assert!(list.iter().all(|a| !a.usable), "cut {cut}");
            assert!(apply(&fx.env, &fx.account, "cam.preset.json", &CLOSED).is_err());
            assert!(
                apply_mix(
                    &fx.env,
                    &fx.account,
                    &[choice("camera", Some("cam"))],
                    &CLOSED
                )
                .is_err()
            );
            assert_eq!(snapshot(&fx.dir.0), before, "cut {cut}");
        }
    }

    #[test]
    fn dates_are_right() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_809), (2026, 12, 22));
        assert_eq!(civil(11_016), (2000, 2, 29));
        assert_eq!(stamp().len(), 15);
    }
}
