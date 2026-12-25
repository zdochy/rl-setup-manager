//! Presets: a list of managed fields with the values to write (draft format 0).
//!
//! A preset file is untrusted input: it is size-limited, every field must be in our catalog,
//! every value must fit its field, and nothing in it is ever executed. `present: false`
//! means "not stored, i.e. the game default": applying it removes the field.
//!
//! A preset may hold only some categories (see `category`). A new file lists them in
//! `categories`, and then holds every field of each listed category (so a field missing
//! there can never be mistaken for a default) and no field of any other. A file without
//! `categories` (the first format) holds the categories of the fields it lists.

use super::SaveError;
use super::category::{self, Category};
use super::format::{ByteValue, Value};
use super::guard::VERSIONS;
use super::settings::{self, Field, Kind};
use serde_json::{Value as Json, json};

pub const FORMAT: &str = "rl-setup-manager preset draft 0";
const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_FIELDS: usize = 200;

#[derive(Debug, Clone)]
pub struct Preset {
    pub name: String,
    /// The categories this preset holds. Applying a category it does not hold is refused.
    pub categories: Vec<Category>,
    pub edits: Vec<(&'static Field, Option<Value>)>,
}

fn bad<T>(why: impl Into<String>) -> Result<T, SaveError> {
    Err(SaveError::Invalid(format!("preset: {}", why.into())))
}

fn hex(s: &str) -> Result<Vec<u8>, SaveError> {
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return bad("bad hex");
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).or_else(|_| bad("bad hex")))
        .collect()
}

fn text<'a>(j: &'a Json, key: &str) -> Result<&'a str, SaveError> {
    match j.get(key) {
        Some(Json::String(s)) => Ok(s),
        _ => bad(format!("{key} is missing or not text")),
    }
}

fn value_of(field: &Field, j: &Json) -> Result<Value, SaveError> {
    let kind_name = text(j, "type")?;
    match (field.kind, kind_name) {
        (Kind::Float(..), "FloatProperty") => {
            let raw = hex(text(j, "bits")?)?;
            let bytes: [u8; 4] = raw
                .try_into()
                .or_else(|_| bad("float bits must be 4 bytes"))?;
            let v = Value::Float(u32::from_le_bytes(bytes));
            // The readable value must agree with the exact bits.
            let shown = j.get("value").and_then(Json::as_f64);
            let exact = f64::from(v.as_f32().unwrap_or(f32::NAN));
            if !shown.is_some_and(|s| (s - exact).abs() < 1e-5) {
                return bad(format!("{}: value and bits disagree", field.name));
            }
            Ok(v)
        }
        (Kind::Bool, "BoolProperty") => match j.get("value").and_then(Json::as_u64) {
            Some(0) => Ok(Value::Bool(false)),
            Some(1) => Ok(Value::Bool(true)),
            _ => bad(format!("{}: bool must be 0 or 1", field.name)),
        },
        (Kind::Int(..), "IntProperty") => j
            .get("value")
            .and_then(Json::as_i64)
            .and_then(|v| i32::try_from(v).ok())
            .map(Value::Int)
            .ok_or_else(|| SaveError::Invalid(format!("preset: {}: bad integer", field.name))),
        (Kind::Resolution, "StrProperty") => Ok(Value::Str(text(j, "value")?.to_string())),
        (Kind::Enum(_), "ByteProperty") => Ok(Value::Byte {
            enum_name: text(j, "enum")?.to_string(),
            value: ByteValue::Name(text(j, "value")?.to_string()),
        }),
        (Kind::Bindings | Kind::StructArray, "ArrayProperty") => {
            let raw = hex(text(j, "raw")?)?;
            if raw.len() < 4 {
                return bad("array too short");
            }
            let count = i32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
            Ok(Value::Array {
                count,
                data: raw[4..].to_vec(),
            })
        }
        _ => bad(format!(
            "{}: type {kind_name} does not fit this field",
            field.name
        )),
    }
}

/// Parses and validates a preset file.
pub fn parse(bytes: &[u8]) -> Result<Preset, SaveError> {
    if bytes.len() > MAX_BYTES {
        return Err(SaveError::TooLarge(bytes.len()));
    }
    let json: Json = serde_json::from_slice(bytes).or_else(|_| bad("not valid JSON"))?;
    if text(&json, "format")? != FORMAT {
        return bad("unknown format");
    }
    // The preset must have been made for the object versions we know.
    let Some(Json::Object(versions)) = json.get("objectVersions") else {
        return bad("objectVersions is missing");
    };
    for (class, expected) in VERSIONS {
        let found = versions
            .get(*class)
            .ok_or_else(|| SaveError::Invalid(format!("preset: no version for {class}")))?;
        let same = match expected {
            Some(v) => found.as_i64() == Some(i64::from(*v)),
            None => found.is_null(),
        };
        if !same {
            return Err(SaveError::Unsupported(format!(
                "preset was made for another version of {class}"
            )));
        }
    }
    let Some(Json::Array(list)) = json.get("fields") else {
        return bad("fields is missing");
    };
    if list.len() > MAX_FIELDS {
        return bad("too many fields");
    }
    let listed = listed_categories(&json)?;
    let mut edits: Vec<(&'static Field, Option<Value>)> = Vec::new();
    for item in list {
        let (class, path) = (text(item, "object")?, text(item, "path")?);
        let Some(field) = settings::find_field(class, path) else {
            return bad(format!("{class}{path} is not a managed field"));
        };
        if edits.iter().any(|(f, _)| std::ptr::eq(*f, field)) {
            return bad(format!("{class}{path} appears twice"));
        }
        if let Some(cats) = &listed
            && !cats.contains(&Category::of(field))
        {
            return bad(format!(
                "{class}{path} is outside the categories this preset lists"
            ));
        }
        let value = match item.get("present") {
            Some(Json::Bool(false)) => None,
            Some(Json::Bool(true)) => {
                let v = value_of(field, item)?;
                settings::validate(field, &v)?;
                Some(v)
            }
            _ => return bad("present must be true or false"),
        };
        edits.push((field, value));
    }
    let categories = match listed {
        Some(cats) => {
            // A listed category holds all its fields: absence must never mean "default".
            for c in &cats {
                if let Some(f) = settings::FIELDS.iter().find(|f| {
                    Category::of(f) == *c && !edits.iter().any(|(e, _)| std::ptr::eq(*e, *f))
                }) {
                    return bad(format!(
                        "category {} is listed but {}{} is missing",
                        c.id(),
                        f.class,
                        f.path()
                    ));
                }
            }
            cats
        }
        None => category::ALL
            .into_iter()
            .filter(|c| edits.iter().any(|(f, _)| Category::of(f) == *c))
            .collect(),
    };
    Ok(Preset {
        name: text(&json, "name")?.chars().take(80).collect(),
        categories,
        edits,
    })
}

/// The `categories` list of a preset file: `None` when the key is absent (first format).
fn listed_categories(json: &Json) -> Result<Option<Vec<Category>>, SaveError> {
    let Some(value) = json.get("categories") else {
        return Ok(None);
    };
    let Json::Array(items) = value else {
        return bad("categories must be a list");
    };
    let mut out: Vec<Category> = Vec::new();
    for item in items {
        let Some(c) = item.as_str().and_then(Category::from_id) else {
            return bad("unknown category");
        };
        if out.contains(&c) {
            return bad("a category is listed twice");
        }
        out.push(c);
    }
    if out.is_empty() {
        return bad("categories is empty");
    }
    Ok(Some(out))
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A short readable form of a value, for lists and diffs. `None` is "not stored" (the default).
pub fn describe(v: &Option<Value>) -> String {
    match v {
        None => "(default)".into(),
        Some(Value::Float(b)) => format!("{}", (f64::from(f32::from_bits(*b)) * 1e4).round() / 1e4),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Int(i)) => i.to_string(),
        Some(Value::Str(s)) => s.clone(),
        Some(Value::Byte {
            value: ByteValue::Name(n),
            ..
        }) => n.clone(),
        Some(Value::Array { count, data }) => match settings::decode_bindings(*count, data) {
            Ok(b) => format!("{} bindings", b.len()),
            Err(_) => format!("{count} elements"),
        },
        Some(other) => format!("{other:?}"),
    }
}

fn value_json(v: &Value) -> Json {
    match v {
        Value::Float(b) => {
            json!({"type": "FloatProperty", "value": f64::from(f32::from_bits(*b)), "bits": to_hex(&b.to_le_bytes())})
        }
        Value::Bool(b) => json!({"type": "BoolProperty", "value": u8::from(*b)}),
        Value::Int(i) => json!({"type": "IntProperty", "value": i}),
        Value::Str(s) => json!({"type": "StrProperty", "value": s}),
        Value::Byte {
            enum_name,
            value: ByteValue::Name(n),
        } => json!({"type": "ByteProperty", "enum": enum_name, "value": n}),
        Value::Array { count, data } => {
            let mut raw = count.to_le_bytes().to_vec();
            raw.extend_from_slice(data);
            json!({"type": "ArrayProperty", "raw": to_hex(&raw)})
        }
        _ => Json::Null,
    }
}

/// Writes the managed fields of a save as a preset file (the text, ready to store).
/// A field that is not stored becomes `present: false`.
pub fn export(tree: &super::format::SaveTree, name: &str) -> Result<String, SaveError> {
    export_categories(tree, name, &category::ALL)
}

/// Like `export`, but only the given categories (each with all of its fields).
pub fn export_categories(
    tree: &super::format::SaveTree,
    name: &str,
    cats: &[Category],
) -> Result<String, SaveError> {
    let mut edits = Vec::new();
    for field in settings::FIELDS
        .iter()
        .filter(|f| cats.contains(&Category::of(f)))
    {
        edits.push((field, settings::read(tree, field)?));
    }
    to_json(name, cats, &edits)
}

/// The text of a preset file for these values. A value of `None` becomes `present: false`.
/// `edits` must hold every field of every listed category.
pub fn to_json(
    name: &str,
    cats: &[Category],
    edits: &[(&Field, Option<Value>)],
) -> Result<String, SaveError> {
    if cats.is_empty() {
        return bad("no category to save");
    }
    let mut fields = Vec::new();
    for (field, value) in edits {
        let mut item = serde_json::Map::new();
        item.insert("object".into(), field.class.into());
        item.insert("path".into(), field.path().into());
        match value {
            None => {
                item.insert("present".into(), false.into());
            }
            Some(v) => {
                item.insert("present".into(), true.into());
                if let Json::Object(m) = value_json(v) {
                    item.extend(m);
                }
            }
        }
        fields.push(Json::Object(item));
    }
    let mut versions = serde_json::Map::new();
    for (c, v) in VERSIONS {
        versions.insert((*c).into(), v.map_or(Json::Null, Json::from));
    }
    // Listed in the game's order, not the caller's.
    let ids: Vec<&str> = category::ALL
        .iter()
        .filter(|c| cats.contains(c))
        .map(|c| c.id())
        .collect();
    let doc = json!({"format": FORMAT, "name": name, "categories": ids, "objectVersions": versions, "fields": fields});
    serde_json::to_string_pretty(&doc).or_else(|_| bad("cannot write the preset"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game;
    use crate::save::files::{self, Platform};
    use crate::save::format::{self};
    use crate::save::guard;
    use crate::save::settings::{CAMERA, FIELDS, PC};
    use std::path::Path;

    fn float_json(class: &str, path: &str, v: f32) -> Json {
        let bits: String = v.to_le_bytes().iter().map(|b| format!("{b:02x}")).collect();
        json!({"object": class, "path": path, "present": true, "type": "FloatProperty", "value": v, "bits": bits})
    }

    fn preset_json(fields: Vec<Json>) -> Json {
        let mut versions = serde_json::Map::new();
        for (c, v) in VERSIONS {
            versions.insert((*c).into(), v.map_or(Json::Null, Json::from));
        }
        json!({"format": FORMAT, "name": "t", "objectVersions": versions, "fields": fields})
    }

    fn parse_json(j: &Json) -> Result<Preset, SaveError> {
        parse(j.to_string().as_bytes())
    }

    #[test]
    fn export_then_parse_gives_the_same_values() {
        let mut t = crate::save::testkit::good_tree(1);
        let fov = settings::find_field(CAMERA, "/Camera/FOV").unwrap();
        settings::write(&mut t, fov, Some(Value::float(109.0))).unwrap();
        let text = export(&t, "mine").unwrap();
        let p = parse(text.as_bytes()).unwrap();
        assert_eq!(p.name, "mine");
        assert_eq!(p.edits.len(), FIELDS.len());
        for (f, v) in &p.edits {
            assert_eq!(
                *v,
                settings::read(&t, f).unwrap(),
                "{}{}",
                f.class,
                f.path()
            );
        }
    }

    #[test]
    fn a_good_preset_parses() {
        let j = preset_json(vec![
            float_json(CAMERA, "/Camera/FOV", 109.0),
            json!({"object": CAMERA, "path": "/Camera/Distance", "present": false}),
            json!({"object": PC, "path": "/bAirPitchSafetyEnabled", "present": true, "type": "BoolProperty", "value": 0}),
        ]);
        let p = parse_json(&j).unwrap();
        assert_eq!(p.edits.len(), 3);
        assert_eq!(p.edits[0].1.as_ref().unwrap().as_f32(), Some(109.0));
        assert_eq!(p.edits[1].1, None);
        assert_eq!(p.edits[2].1, Some(Value::Bool(false)));
    }

    #[test]
    fn category_lists_are_checked_strictly() {
        use crate::save::category::Category;
        let all = export(&crate::save::testkit::good_tree(1), "t").unwrap();
        let doc: Json = serde_json::from_str(&all).unwrap();
        // Written by us: lists every category.
        assert_eq!(doc["categories"].as_array().unwrap().len(), 5);
        let parsed = parse(all.as_bytes()).unwrap();
        assert_eq!(parsed.categories.len(), 5);

        let cam = export_categories(
            &crate::save::testkit::good_tree(1),
            "t",
            &[Category::Camera],
        )
        .unwrap();
        let p = parse(cam.as_bytes()).unwrap();
        assert_eq!(p.categories, [Category::Camera]);
        assert!(
            p.edits
                .iter()
                .all(|(f, _)| Category::of(f) == Category::Camera)
        );
        assert!(export_categories(&crate::save::testkit::good_tree(1), "t", &[]).is_err());

        let mutate = |f: &dyn Fn(&mut Json)| {
            let mut d: Json = serde_json::from_str(&cam).unwrap();
            f(&mut d);
            parse(d.to_string().as_bytes())
        };
        // A listed category with a field missing.
        assert!(
            mutate(&|d| {
                d["fields"].as_array_mut().unwrap().pop();
            })
            .is_err()
        );
        // A field outside the listed categories.
        let other: Json = serde_json::from_str(&all).unwrap();
        let video = other["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["object"] == crate::save::settings::VIDEO)
            .unwrap()
            .clone();
        assert!(mutate(&|d| d["fields"].as_array_mut().unwrap().push(video.clone())).is_err());
        // Unknown, repeated and empty lists.
        assert!(mutate(&|d| d["categories"] = json!(["sound"])).is_err());
        assert!(mutate(&|d| d["categories"] = json!(["camera", "camera"])).is_err());
        assert!(mutate(&|d| d["categories"] = json!([])).is_err());
        assert!(mutate(&|d| d["categories"] = json!("camera")).is_err());
    }

    #[test]
    fn hostile_presets_are_refused() {
        let ok = float_json(CAMERA, "/Camera/FOV", 109.0);
        let cases: Vec<(&str, Json)> = vec![
            (
                "unknown field",
                preset_json(vec![float_json(CAMERA, "/Camera/Nope", 1.0)]),
            ),
            (
                "unknown class",
                preset_json(vec![float_json("Evil.Class", "/Camera/FOV", 1.0)]),
            ),
            (
                "out of range",
                preset_json(vec![float_json(CAMERA, "/Camera/FOV", 500.0)]),
            ),
            (
                "nan",
                preset_json(vec![
                    json!({"object": CAMERA, "path": "/Camera/FOV", "present": true, "type": "FloatProperty", "value": 1.0, "bits": "0000c07f"}),
                ]),
            ),
            (
                "bits and value disagree",
                preset_json(vec![
                    json!({"object": CAMERA, "path": "/Camera/FOV", "present": true, "type": "FloatProperty", "value": 90.0, "bits": "0000dc42"}),
                ]),
            ),
            ("duplicate", preset_json(vec![ok.clone(), ok.clone()])),
            (
                "wrong type",
                preset_json(vec![
                    json!({"object": CAMERA, "path": "/Camera/FOV", "present": true, "type": "IntProperty", "value": 100}),
                ]),
            ),
            (
                "bad present",
                preset_json(vec![
                    json!({"object": CAMERA, "path": "/Camera/FOV", "present": "yes"}),
                ]),
            ),
            (
                "bad bool",
                preset_json(vec![
                    json!({"object": PC, "path": "/bAirPitchSafetyEnabled", "present": true, "type": "BoolProperty", "value": 2}),
                ]),
            ),
            (
                "bad hex",
                preset_json(vec![
                    json!({"object": PC, "path": "/PCBindings", "present": true, "type": "ArrayProperty", "raw": "zz"}),
                ]),
            ),
            (
                "junk array",
                preset_json(vec![
                    json!({"object": PC, "path": "/PCBindings", "present": true, "type": "ArrayProperty", "raw": "0500000001020304"}),
                ]),
            ),
            (
                "huge count",
                preset_json(vec![
                    json!({"object": PC, "path": "/PCBindings", "present": true, "type": "ArrayProperty", "raw": "ffffff7f"}),
                ]),
            ),
        ];
        for (what, j) in cases {
            assert!(parse_json(&j).is_err(), "{what} was accepted");
        }
        // Wrong format, wrong versions, junk, empty, too big.
        let mut j = preset_json(vec![ok.clone()]);
        j["format"] = json!("other");
        assert!(parse_json(&j).is_err());
        let mut j = preset_json(vec![ok.clone()]);
        j["objectVersions"][CAMERA] = json!(9);
        assert!(matches!(parse_json(&j), Err(SaveError::Unsupported(_))));
        for junk in [&b""[..], b"{", b"[]", b"null", b"\xff\xfe"] {
            assert!(parse(junk).is_err());
        }
        assert!(matches!(
            parse(&vec![b' '; MAX_BYTES + 1]),
            Err(SaveError::TooLarge(_))
        ));
        let many: Vec<Json> = (0..=MAX_FIELDS).map(|_| ok.clone()).collect();
        assert!(parse_json(&preset_json(many)).is_err());
    }

    fn fmt(v: &Option<Value>) -> String {
        describe(v)
    }

    /// Manual test. `RL_TEST_COPY` = a COPY of the TAGame folder, `RL_TEST_PRESET` = the preset file.
    /// Applies the preset to the copy only and prints before/after/expected for every field.
    #[test]
    fn manual_apply_preset_to_a_copy() {
        let (Ok(copy), Ok(preset_path)) = (
            std::env::var("RL_TEST_COPY"),
            std::env::var("RL_TEST_PRESET"),
        ) else {
            return;
        };
        let lower = copy.replace('\\', "/").to_lowercase();
        assert!(
            !lower.contains("my games/rocket league"),
            "this is the live game folder"
        );
        let preset = parse(&std::fs::read(preset_path).unwrap()).unwrap();
        let mut groups = files::list_groups(Path::new(&copy)).unwrap();
        groups.retain(|g| g.platform == Platform::Epic);
        assert_eq!(groups.len(), 1, "the copy must hold one account group");
        let group = &groups[0];

        // Round-trip of every file as it is, before anything changes.
        let open = guard::open_group(group, game::status).unwrap();
        for l in &open.state().loaded {
            let plain = crate::save::crypto::unseal(&l.bytes).unwrap();
            assert_eq!(format::serialize(&l.tree).unwrap(), plain);
            assert_eq!(crate::save::crypto::seal(&plain).unwrap(), l.bytes);
        }
        eprintln!(
            "ROUND-TRIP before: {} file(s) decode and re-encode to the same bytes",
            open.state().loaded.len()
        );
        eprintln!("PICKED: {}", open.state().reason);

        let before: Vec<Option<Value>> = preset
            .edits
            .iter()
            .map(|(f, _)| open.read(f).unwrap())
            .collect();
        let plan = open.plan(&preset.edits).unwrap();
        let backups = Path::new(&copy).join("backups");
        guard::commit(&plan, &backups, game::status).unwrap();

        let after_open = guard::open_group(group, game::status).unwrap();
        eprintln!(
            "{:<58} {:<24} {:<24} {:<24} OK",
            "FIELD", "BEFORE", "AFTER", "EXPECTED"
        );
        let mut bad = 0;
        for ((field, want), was) in preset.edits.iter().zip(&before) {
            let now = after_open.read(field).unwrap();
            // Expected: the preset value, or absent when it is absent or equals the default.
            let expected = want
                .clone()
                .filter(|v| settings::default_value_of(field).as_ref() != Some(v));
            let ok = now == expected;
            bad += usize::from(!ok);
            let name = format!(
                "{}{}",
                field
                    .class
                    .trim_start_matches("TAGame.")
                    .trim_end_matches("_TA"),
                field.path()
            );
            eprintln!(
                "{name:<58} {:<24.24} {:<24.24} {:<24.24} {}",
                fmt(was),
                fmt(&now),
                fmt(&expected),
                if ok { "yes" } else { "NO" }
            );
        }
        // Everything outside the managed fields must be untouched, in every file.
        for (l, a) in open.state().loaded.iter().zip(&after_open.state().loaded) {
            let strip = |t: &format::SaveTree| {
                let mut t = t.clone();
                for f in &FIELDS {
                    settings::write(&mut t, f, None).ok();
                }
                t
            };
            assert_eq!(
                strip(&l.tree),
                strip(&a.tree),
                "something outside the managed fields changed"
            );
            let plain = crate::save::crypto::unseal(&a.bytes).unwrap();
            assert_eq!(
                crate::save::crypto::seal(&format::serialize(&a.tree).unwrap()).unwrap(),
                a.bytes
            );
            assert_eq!(format::serialize(&a.tree).unwrap(), plain);
        }
        eprintln!(
            "ROUND-TRIP after: files decode and re-encode to the same bytes; nothing outside the {} managed fields changed",
            FIELDS.len()
        );
        assert_eq!(bad, 0, "{bad} field(s) differ from what was expected");
    }
}
