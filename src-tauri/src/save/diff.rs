//! What changes between two values of a managed field, in words a player can read.
//! Scalars give one change; arrays (bindings, video options) give one change per action or
//! option, never just an element count.

use super::format::{ByteValue, Prop, Value, parse_struct_array};
use super::settings::{self, Binding, Field, Kind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// What changed inside an array field ("Steer left"); `None` for a plain setting.
    pub label: Option<String>,
    pub current: String,
    pub new: String,
}

/// A binding the file does not list: the game uses its own default.
const NONE: &str = "Default";

/// "SteerLeft" -> "Steer left", "XboxTypeS_RightShoulder" -> "Right shoulder".
pub fn humanize(s: &str) -> String {
    let s = s.strip_prefix("XboxTypeS_").unwrap_or(s);
    if s.chars().count() <= 2 {
        return s.to_string();
    }
    let mut out = String::new();
    let mut prev: Option<char> = None;
    for c in s.chars() {
        if c == '_' {
            out.push(' ');
        } else {
            if c.is_uppercase() && prev.is_some_and(|p| p.is_lowercase()) {
                out.push(' ');
            }
            out.push(c);
        }
        prev = Some(c);
    }
    let mut chars = out.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
        None => out,
    }
}

/// What a binding does, in the words of the game's menu where its file uses another name.
pub fn action_name(action: &str) -> String {
    match action {
        "Handbrake" => "Powerslide".into(),
        "SecondaryCamera" => "Ball cam".into(),
        "RearCamera" => "Rear view".into(),
        "RollLeft" => "Air roll left".into(),
        "RollRight" => "Air roll right".into(),
        "ToggleRoll" => "Air roll".into(),
        "ToggleScoreView" => "Scoreboard".into(),
        _ => humanize(action),
    }
}

pub fn key_text(b: &Binding) -> String {
    // A key set to "None" is a button the player unbound on purpose.
    if b.key == "None" {
        return "Unbound".to_string();
    }
    let mut t = humanize(&b.key);
    if b.axis_sign != "AxisSign_None" {
        t += &format!(
            " ({})",
            humanize(b.axis_sign.trim_start_matches("AxisSign_")).to_lowercase()
        );
    }
    if b.press_type != "BPT_Normal" {
        t += &format!(
            " ({})",
            humanize(b.press_type.trim_start_matches("BPT_")).to_lowercase()
        );
    }
    t
}

/// Order-insensitive equality of two lists.
fn same_set<T: PartialEq + Clone>(a: &[T], b: &[T]) -> bool {
    let mut rest = b.to_vec();
    a.len() == b.len()
        && a.iter().all(|x| match rest.iter().position(|y| y == x) {
            Some(i) => {
                rest.swap_remove(i);
                true
            }
            None => false,
        })
}

fn join(items: &[String]) -> String {
    if items.is_empty() {
        NONE.into()
    } else {
        items.join(", ")
    }
}

/// Groups elements by action, in order of first appearance in `now` then `then`.
fn bindings_changes(now: &[Binding], then: &[Binding]) -> Vec<Change> {
    let mut actions: Vec<&str> = Vec::new();
    for b in now.iter().chain(then) {
        if !actions.contains(&b.action.as_str()) {
            actions.push(&b.action);
        }
    }
    let mut out = Vec::new();
    for action in actions {
        let a: Vec<Binding> = now.iter().filter(|b| b.action == action).cloned().collect();
        let b: Vec<Binding> = then
            .iter()
            .filter(|b| b.action == action)
            .cloned()
            .collect();
        if same_set(&a, &b) {
            continue;
        }
        out.push(Change {
            label: Some(action_name(action)),
            current: join(&a.iter().map(key_text).collect::<Vec<_>>()),
            new: join(&b.iter().map(key_text).collect::<Vec<_>>()),
        });
    }
    out
}

fn prop_text(p: &Prop) -> String {
    match &p.value {
        Value::Bool(b) => if *b { "on" } else { "off" }.into(),
        Value::Int(i) => i.to_string(),
        Value::Float(bits) => format!("{}", (f64::from(f32::from_bits(*bits)) * 1e4).round() / 1e4),
        Value::Str(s) | Value::Name(s) => s.clone(),
        Value::Byte {
            value: ByteValue::Name(n),
            ..
        } => n.clone(),
        other => format!("{other:?}"),
    }
}

/// An element of an array of structs: its first property names it, the rest is its value.
fn element(props: &[Prop]) -> (String, String) {
    let Some((first, rest)) = props.split_first() else {
        return (String::new(), String::new());
    };
    let value = if rest.is_empty() {
        prop_text(first)
    } else {
        rest.iter()
            .map(|p| format!("{} {}", humanize(&p.name), prop_text(p)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    (prop_text(first), value)
}

fn elements(v: &Option<Value>) -> Option<Vec<(String, String)>> {
    match v {
        None => Some(Vec::new()),
        Some(Value::Array { count, data }) => parse_struct_array(*count, data)
            .ok()
            .map(|e| e.iter().map(|p| element(p)).collect()),
        Some(_) => None,
    }
}

fn struct_array_changes(now: &[(String, String)], then: &[(String, String)]) -> Vec<Change> {
    let mut keys: Vec<&str> = Vec::new();
    for (k, _) in now.iter().chain(then) {
        if !keys.contains(&k.as_str()) {
            keys.push(k);
        }
    }
    let mut out = Vec::new();
    for key in keys {
        let pick = |list: &[(String, String)]| -> Vec<String> {
            list.iter()
                .filter(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
                .collect()
        };
        let (a, b) = (pick(now), pick(then));
        if same_set(&a, &b) {
            continue;
        }
        out.push(Change {
            label: Some(humanize(key)),
            current: join(&a),
            new: join(&b),
        });
    }
    out
}

/// The changes between the current value of a field and the one it would get. Empty when
/// they are equal.
pub fn changes(
    field: &Field,
    now: &Option<Value>,
    then: &Option<Value>,
    describe: impl Fn(&Option<Value>) -> String,
) -> Vec<Change> {
    if now == then {
        return Vec::new();
    }
    let whole = || {
        vec![Change {
            label: None,
            current: describe(now),
            new: describe(then),
        }]
    };
    // The same entries in another order: the file still changes, so say so.
    let reordered = || {
        vec![Change {
            label: Some("Order of entries".into()),
            current: "as in the game".into(),
            new: "as in the preset".into(),
        }]
    };
    match field.kind {
        Kind::Bindings => {
            let decode = |v: &Option<Value>| match v {
                None => Some(Vec::new()),
                Some(Value::Array { count, data }) => settings::decode_bindings(*count, data).ok(),
                Some(_) => None,
            };
            match (decode(now), decode(then)) {
                (Some(a), Some(b)) => {
                    let c = bindings_changes(&a, &b);
                    if c.is_empty() { reordered() } else { c }
                }
                _ => whole(),
            }
        }
        Kind::StructArray => match (elements(now), elements(then)) {
            (Some(a), Some(b)) => {
                let c = struct_array_changes(&a, &b);
                if c.is_empty() { reordered() } else { c }
            }
            _ => whole(),
        },
        _ => whole(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::settings::{FIELDS, PC};

    fn b(action: &str, key: &str) -> Binding {
        Binding {
            action: action.into(),
            key: key.into(),
            axis_sign: "AxisSign_None".into(),
            press_type: "BPT_Normal".into(),
            remappable: "Remappable_All".into(),
            speed: 0,
            required: false,
        }
    }

    fn pc_bindings() -> &'static Field {
        FIELDS
            .iter()
            .find(|f| f.class == PC && f.name == "PCBindings")
            .unwrap()
    }

    fn arr(list: &[Binding]) -> Option<Value> {
        Some(settings::encode_bindings(list).unwrap())
    }

    fn show(v: &Option<Value>) -> String {
        crate::save::preset::describe(v)
    }

    #[test]
    fn an_unbound_key_reads_unbound_whatever_its_axis_sign() {
        let mut k = b("SteerLeft", "None");
        assert_eq!(key_text(&k), "Unbound");
        k.axis_sign = "AxisSign_Positive".into();
        assert_eq!(key_text(&k), "Unbound");
        k.axis_sign = "AxisSign_Negative".into();
        assert_eq!(key_text(&k), "Unbound");
    }

    #[test]
    fn a_changed_binding_is_listed_with_old_and_new_keys() {
        let now = arr(&[
            b("SteerLeft", "Q"),
            b("SteerRight", "D"),
            b("Jump", "SpaceBar"),
        ]);
        let then = arr(&[b("Jump", "SpaceBar"), b("SteerRight", "D")]);
        let c = changes(pc_bindings(), &now, &then, show);
        assert_eq!(c.len(), 1, "{c:?}");
        assert_eq!(c[0].label.as_deref(), Some("Steer left"));
        assert_eq!((c[0].current.as_str(), c[0].new.as_str()), ("Q", "Default"));
        // The other way round: a binding that appears.
        let c = changes(pc_bindings(), &then, &now, show);
        assert_eq!((c[0].current.as_str(), c[0].new.as_str()), ("Default", "Q"));
    }

    #[test]
    fn the_same_bindings_in_another_order_change_only_the_order() {
        let a = arr(&[
            b("Jump", "SpaceBar"),
            b("Jump", "L"),
            b("Boost", "LeftMouseButton"),
        ]);
        let z = arr(&[
            b("Boost", "LeftMouseButton"),
            b("Jump", "L"),
            b("Jump", "SpaceBar"),
        ]);
        let c = changes(pc_bindings(), &a, &z, show);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].label.as_deref(), Some("Order of entries"));
        assert!(changes(pc_bindings(), &a, &a.clone(), show).is_empty());
    }

    #[test]
    fn an_extra_key_on_one_action_and_a_press_type_are_shown() {
        let a = arr(&[b("Jump", "SpaceBar")]);
        let mut hold = b("Jump", "SpaceBar");
        hold.press_type = "BPT_Hold".into();
        let z = arr(&[b("Jump", "SpaceBar"), b("Jump", "L"), hold]);
        let c = changes(pc_bindings(), &a, &z, show);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].current, "Space bar");
        assert!(
            c[0].new.contains("L") && c[0].new.contains("hold"),
            "{}",
            c[0].new
        );
    }

    #[test]
    fn scalars_keep_one_row_and_bindings_never_collapse_to_a_count() {
        let fov = FIELDS.iter().find(|f| f.name == "FOV").unwrap();
        let c = changes(
            fov,
            &Some(Value::float(108.0)),
            &Some(Value::float(110.0)),
            show,
        );
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].label, None);
        assert_eq!((c[0].current.as_str(), c[0].new.as_str()), ("108", "110"));
        assert!(changes(fov, &None, &None, show).is_empty());
        let now = arr(&[b("Jump", "A")]);
        let then = arr(&[b("Jump", "B")]);
        let c = changes(pc_bindings(), &now, &then, show);
        assert_ne!(c[0].current, "1 bindings");
        assert_eq!((c[0].current.as_str(), c[0].new.as_str()), ("A", "B"));
    }

    #[test]
    fn names_read_like_words() {
        assert_eq!(humanize("SteerLeft"), "Steer left");
        assert_eq!(action_name("SteerLeft"), "Steer left");
        assert_eq!(action_name("Handbrake"), "Powerslide");
        assert_eq!(humanize("XboxTypeS_RightShoulder"), "Right shoulder");
        assert_eq!(humanize("Q"), "Q");
        assert_eq!(humanize("LeftMouseButton"), "Left mouse button");
        assert_eq!(humanize("Throttle_Forward"), "Throttle forward");
    }

    #[test]
    fn undecodable_arrays_fall_back_to_a_whole_value_change() {
        let junk = Some(Value::Array {
            count: 3,
            data: vec![1, 2, 3],
        });
        let c = changes(pc_bindings(), &junk, &arr(&[b("Jump", "A")]), show);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].label, None);
    }
}
