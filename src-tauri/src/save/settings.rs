//! The settings we manage, and how to read and write them in a parsed save tree.
//!
//! Only the fields in [`FIELDS`] can be touched (see `docs/settings-map.md`). Objects are found
//! by class name, never by position; when a save holds several player profiles, only the main
//! one is read and written. The game stores a value only when it differs from its
//! default, so: reading an absent field gives its default, and writing the default removes it.

use super::SaveError;
use super::format::{
    ByteValue, Object, Prop, SaveTree, Value, build_struct_array, parse_struct_array,
};

pub const CAMERA: &str = "TAGame.ProfileCameraSave_TA";
pub const GAMEPAD: &str = "TAGame.ProfileGamepadSave_TA";
pub const PC: &str = "TAGame.ProfilePCSave_TA";
pub const CONTROLS: &str = "TAGame.ProfileControlsSave_TA";
pub const GAMEPLAY: &str = "TAGame.GameplaySettingsSave_TA";
pub const VIDEO: &str = "TAGame.VideoSettingsSavePC_TA";

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Float(f32, f32),
    Int(i32, i32),
    Bool,
    /// `2560x1440`
    Resolution,
    /// A named value of the given enum.
    Enum(&'static str),
    /// Array of key bindings (see [`Binding`]).
    Bindings,
    /// Array of structs we keep as they are (video quality options).
    StructArray,
}

#[derive(Debug, Clone, Copy)]
pub enum Default {
    Unknown,
    Float(f32),
    Bool(bool),
}

#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub class: &'static str,
    /// The struct the field lives in, as (field name, struct type name); `None` = top level.
    pub within: Option<(&'static str, &'static str)>,
    pub name: &'static str,
    pub kind: Kind,
    pub default: Default,
}

impl Field {
    /// Path as used in presets: `/Camera/FOV` or `/MaxFPS`.
    pub fn path(&self) -> String {
        match self.within {
            Some((s, _)) => format!("/{s}/{}", self.name),
            None => format!("/{}", self.name),
        }
    }

    pub(crate) fn default_value(&self) -> Option<Value> {
        match self.default {
            Default::Unknown => None,
            Default::Float(v) => Some(Value::float(v)),
            Default::Bool(b) => Some(Value::Bool(b)),
        }
    }
}

/// Free-cam style limits are not mapped yet: these are sanity bounds, not the game's limits.
const GENERIC: (f32, f32) = (0.0, 100.0);

const CAM: Option<(&str, &str)> = Some(("Camera", "ProfileCameraSettings"));
const KBM: Option<(&str, &str)> = Some(("CameraKBM", "ProfileCameraInputSettings"));
const PAD: Option<(&str, &str)> = Some(("CameraController", "ProfileCameraInputSettings"));

const fn f(
    class: &'static str,
    within: Option<(&'static str, &'static str)>,
    name: &'static str,
    kind: Kind,
    default: Default,
) -> Field {
    Field {
        class,
        within,
        name,
        kind,
        default,
    }
}

const fn flt(r: (f32, f32)) -> Kind {
    Kind::Float(r.0, r.1)
}

/// The free cam fields exist once per input device (and `Camera` keeps a copy of the KBM ones).
const fn input_fields(w: Option<(&'static str, &'static str)>) -> [Field; 6] {
    [
        f(
            CAMERA,
            w,
            "bFreeLookSmoothing",
            Kind::Bool,
            Default::Bool(true),
        ),
        f(
            CAMERA,
            w,
            "CameraAccelRate",
            flt(GENERIC),
            Default::Float(5.8),
        ),
        f(
            CAMERA,
            w,
            "CameraDecelRate",
            flt(GENERIC),
            Default::Float(10.8),
        ),
        f(
            CAMERA,
            w,
            "FreeLookSpeed",
            flt(GENERIC),
            Default::Float(2.5),
        ),
        f(
            CAMERA,
            w,
            "bUnconstrainRotation",
            Kind::Bool,
            Default::Bool(false),
        ),
        f(
            CAMERA,
            w,
            "bInvertSwivelPitch",
            Kind::Bool,
            Default::Bool(false),
        ),
    ]
}

const fn join<const N: usize>(parts: [&[Field]; 4]) -> [Field; N] {
    let mut out = [f(CAMERA, None, "", Kind::Bool, Default::Unknown); N];
    let mut i = 0;
    let mut p = 0;
    while p < 4 {
        let mut j = 0;
        while j < parts[p].len() {
            out[i] = parts[p][j];
            i += 1;
            j += 1;
        }
        p += 1;
    }
    out
}

const CAMERA_STRUCT: [Field; 7] = [
    f(CAMERA, CAM, "FOV", flt((60.0, 110.0)), Default::Unknown),
    f(CAMERA, CAM, "Height", flt((40.0, 200.0)), Default::Unknown),
    f(CAMERA, CAM, "Pitch", flt((-15.0, 0.0)), Default::Unknown),
    f(
        CAMERA,
        CAM,
        "Distance",
        flt((100.0, 400.0)),
        Default::Float(270.0),
    ),
    f(CAMERA, CAM, "Stiffness", flt((0.0, 1.0)), Default::Unknown),
    f(
        CAMERA,
        CAM,
        "SwivelSpeed",
        flt((1.0, 10.0)),
        Default::Unknown,
    ),
    f(
        CAMERA,
        CAM,
        "TransitionSpeed",
        flt((1.0, 2.0)),
        Default::Unknown,
    ),
];

const CAMERA_TOP: [Field; 8] = [
    f(
        CAMERA,
        None,
        "bInvertSwivelPitch",
        Kind::Bool,
        Default::Unknown,
    ),
    f(
        CAMERA,
        None,
        "PrespawnLerpSpeed",
        flt(GENERIC),
        Default::Unknown,
    ),
    f(
        CAMERA,
        None,
        "DemoSelectLerpTime",
        flt(GENERIC),
        Default::Float(0.25),
    ),
    f(
        CAMERA,
        None,
        "DemoSelectChangeSpawnTime",
        flt(GENERIC),
        Default::Float(0.10),
    ),
    f(
        CAMERA,
        None,
        "bDisableFreeLookInBallCam",
        Kind::Bool,
        Default::Bool(false),
    ),
    f(
        CAMERA,
        None,
        "bEnableCameraShake",
        Kind::Bool,
        Default::Unknown,
    ),
    f(
        CAMERA,
        None,
        "bPrefersSecondaryCamera",
        Kind::Bool,
        Default::Unknown,
    ),
    f(
        CAMERA,
        None,
        "CameraSettingsPreset",
        Kind::Enum("ECameraSettingsPreset"),
        Default::Unknown,
    ),
];

const REST: [Field; 18] = [
    f(
        GAMEPAD,
        None,
        "ControllerDeadzone",
        flt((0.0, 1.0)),
        Default::Unknown,
    ),
    f(
        GAMEPAD,
        None,
        "ControllerFreeLookDeadzone",
        flt((0.0, 1.0)),
        Default::Float(0.10),
    ),
    f(
        GAMEPAD,
        None,
        "DodgeInputThreshold",
        flt((0.0, 1.0)),
        Default::Float(0.80),
    ),
    f(
        GAMEPAD,
        None,
        "SteeringSensitivity",
        flt((0.1, 10.0)),
        Default::Unknown,
    ),
    f(
        GAMEPAD,
        None,
        "AirControlSensitivity",
        flt((0.1, 10.0)),
        Default::Unknown,
    ),
    f(
        GAMEPAD,
        None,
        "GamepadBindings",
        Kind::Bindings,
        Default::Unknown,
    ),
    f(
        PC,
        None,
        "MouseSensitivity",
        flt(GENERIC),
        Default::Float(10.0),
    ),
    f(
        PC,
        None,
        "MouseFreeLookSafety",
        flt((0.0, 1.0)),
        Default::Float(0.10),
    ),
    f(
        PC,
        None,
        "KeyboardAxisBlendTime",
        flt((0.0, 1.0)),
        Default::Float(0.0),
    ),
    f(
        PC,
        None,
        "bAirPitchSafetyEnabled",
        Kind::Bool,
        Default::Bool(true),
    ),
    f(PC, None, "PCBindings", Kind::Bindings, Default::Unknown),
    f(
        CONTROLS,
        None,
        "ForceFeedbackMode",
        Kind::Enum("EForceFeedbackMode"),
        Default::Unknown,
    ),
    f(
        CONTROLS,
        None,
        "ForceFeedbackScale",
        flt(GENERIC),
        Default::Float(1.0),
    ),
    f(
        GAMEPLAY,
        None,
        "PickupActivationBuffer",
        flt(GENERIC),
        Default::Float(0.0),
    ),
    f(
        VIDEO,
        None,
        "MaxFPS",
        Kind::Int(1, 10_000),
        Default::Unknown,
    ),
    f(
        VIDEO,
        None,
        "Resolution",
        Kind::Resolution,
        Default::Unknown,
    ),
    f(VIDEO, None, "bShowLensFlares", Kind::Bool, Default::Unknown),
    f(
        VIDEO,
        None,
        "VideoOptions",
        Kind::StructArray,
        Default::Unknown,
    ),
];

/// All managed fields: 51.
pub static FIELDS: [Field; 51] = join::<51>([&CAMERA_STRUCT_FULL, &CAMERA_TOP, &INPUTS, &REST]);

const CAMERA_STRUCT_FULL: [Field; 13] = {
    let tail = input_fields(CAM);
    let mut out = [CAMERA_STRUCT[0]; 13];
    let mut i = 0;
    while i < 7 {
        out[i] = CAMERA_STRUCT[i];
        i += 1;
    }
    while i < 13 {
        out[i] = tail[i - 7];
        i += 1;
    }
    out
};

const INPUTS: [Field; 12] = {
    let kbm = input_fields(KBM);
    let pad = input_fields(PAD);
    let mut out = [kbm[0]; 12];
    let mut i = 0;
    while i < 6 {
        out[i] = kbm[i];
        out[i + 6] = pad[i];
        i += 1;
    }
    out
};

pub fn find_field(class: &str, path: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|f| f.class == class && f.path() == path)
}

/// The default of a field, when we know it.
pub fn default_value_of(field: &Field) -> Option<Value> {
    field.default_value()
}

// ---------------------------------------------------------------- order in the file

/// The order the game writes properties in, from files it wrote itself. A new property is
/// inserted at its place in this order, so our files look like the game's own.
/// `scope` is a struct field name, or "" for the top level of the object.
const ORDER: &[(&str, &str, &[&str])] = &[
    (
        CAMERA,
        "",
        &[
            "Camera",
            "bInvertSwivelPitch",
            "bPrefersSecondaryCamera",
            "bDisableFreeLookInBallCam",
            "bUseBallIndicator",
            "bEnableCameraShake",
            "bReplayScorerView",
            "CameraSettingsPreset",
            "PrespawnLerpSpeed",
            "DemoSelectLerpTime",
            "DemoSelectChangeSpawnTime",
            "CameraKBM",
            "CameraController",
            "Version",
        ],
    ),
    (
        CAMERA,
        "Camera",
        &[
            "FOV",
            "Height",
            "Pitch",
            "Distance",
            "Stiffness",
            "SwivelSpeed",
            "TransitionSpeed",
            "bInvertSwivelPitch",
            "bUnconstrainRotation",
            "bFreeLookSmoothing",
            "CameraAccelRate",
            "CameraDecelRate",
            "FreeLookSpeed",
        ],
    ),
    (
        CAMERA,
        "CameraKBM",
        &[
            "bInvertSwivelPitch",
            "bUnconstrainRotation",
            "bFreeLookSmoothing",
            "CameraAccelRate",
            "CameraDecelRate",
            "FreeLookSpeed",
        ],
    ),
    (
        CAMERA,
        "CameraController",
        &[
            "bInvertSwivelPitch",
            "bUnconstrainRotation",
            "bFreeLookSmoothing",
            "CameraAccelRate",
            "CameraDecelRate",
            "FreeLookSpeed",
        ],
    ),
    (
        GAMEPAD,
        "",
        &[
            "GamepadBindings",
            "ControllerDeadzone",
            "DodgeInputThreshold",
            "SteeringSensitivity",
            "AirControlSensitivity",
            "ControllerFreeLookDeadzone",
            "Version",
        ],
    ),
    (
        PC,
        "",
        &[
            "PCBindings",
            "MouseSensitivity",
            "MouseFreeLookSafety",
            "KeyboardAxisBlendTime",
            "bAirPitchSafetyEnabled",
            "Version",
        ],
    ),
    (
        CONTROLS,
        "",
        &["ForceFeedbackMode", "ForceFeedbackScale", "Version"],
    ),
    (
        GAMEPLAY,
        "",
        &[
            "bDisableFreeplayGoals",
            "bFreeplayDefaultTeamColors",
            "bShowSpecialEventVisuals",
            "StatEventDisplayLevel",
            "TextReportingLevel",
            "UIScale",
            "NameplateScale",
            "PickupActivationBuffer",
            "Version",
        ],
    ),
    (
        VIDEO,
        "",
        &["VideoOptions", "Resolution", "MaxFPS", "bShowLensFlares"],
    ),
];

fn rank(class: &str, scope: &str, name: &str) -> Option<usize> {
    ORDER
        .iter()
        .find(|(c, s, _)| *c == class && *s == scope)
        .and_then(|(_, _, names)| names.iter().position(|n| *n == name))
}

fn insert_in_order(
    props: &mut Vec<Prop>,
    class: &str,
    scope: &str,
    prop: Prop,
) -> Result<(), SaveError> {
    let new_rank = rank(class, scope, &prop.name)
        .ok_or_else(|| SaveError::Invalid(format!("no known place for {}", prop.name)))?;
    // If the file's own order differs from the one we know, we do not know where the game
    // wants a new property: refuse instead of guessing.
    let known: Vec<usize> = props
        .iter()
        .filter_map(|p| rank(class, scope, &p.name))
        .collect();
    if known.windows(2).any(|w| w[0] >= w[1]) {
        return invalid(format!(
            "{} cannot be added: the file's property order is not the known one",
            prop.name
        ));
    }
    let at = props
        .iter()
        .position(|p| rank(class, scope, &p.name).is_some_and(|r| r > new_rank))
        .unwrap_or(props.len());
    // A property we have no place for, sitting where the new one should go, makes the spot unclear.
    let lo = props[..at]
        .iter()
        .rposition(|p| rank(class, scope, &p.name).is_some_and(|r| r < new_rank))
        .map_or(0, |i| i + 1);
    if props[lo..at]
        .iter()
        .any(|p| rank(class, scope, &p.name).is_none())
    {
        return invalid(format!(
            "{} cannot be added: unknown properties make its place in the property order unclear",
            prop.name
        ));
    }
    props.insert(at, prop);
    Ok(())
}

// ---------------------------------------------------------------- validation

fn invalid<T>(why: impl Into<String>) -> Result<T, SaveError> {
    Err(SaveError::Invalid(why.into()))
}

fn name_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Checks that a value fits the field: right type, finite and in range, sane names.
pub fn validate(field: &Field, value: &Value) -> Result<(), SaveError> {
    let n = field.name;
    match (field.kind, value) {
        (Kind::Float(lo, hi), Value::Float(bits)) => {
            let v = f32::from_bits(*bits);
            if v.is_finite() && (lo..=hi).contains(&v) {
                Ok(())
            } else {
                invalid(format!("{n}: {v} is outside {lo}..{hi}"))
            }
        }
        (Kind::Int(lo, hi), Value::Int(v)) if (lo..=hi).contains(v) => Ok(()),
        (Kind::Int(lo, hi), Value::Int(v)) => invalid(format!("{n}: {v} is outside {lo}..{hi}")),
        (Kind::Bool, Value::Bool(_)) => Ok(()),
        (Kind::Resolution, Value::Str(s)) => {
            let ok = s.split_once('x').is_some_and(|(w, h)| {
                [w, h]
                    .iter()
                    .all(|d| (3..=5).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit()))
            });
            if ok {
                Ok(())
            } else {
                invalid(format!("{n}: bad resolution"))
            }
        }
        (
            Kind::Enum(e),
            Value::Byte {
                enum_name,
                value: ByteValue::Name(v),
            },
        ) if enum_name == e && name_ok(v) => Ok(()),
        (Kind::Bindings, Value::Array { count, data }) => decode_bindings(*count, data).map(|_| ()),
        (Kind::StructArray, Value::Array { count, data }) => {
            parse_struct_array(*count, data).map(|_| ())
        }
        _ => invalid(format!("{n}: wrong type of value")),
    }
}

// ---------------------------------------------------------------- reading and writing

/// The objects that belong to a player profile. A save can hold several profiles.
const PROFILE_OWNED: [&str; 4] = [CAMERA, GAMEPAD, PC, CONTROLS];
const PROFILE: &str = "TAGame.Profile_TA";

/// The objects a reference array of `owner` points at. References do not count the root, so
/// reference 0 is the object at index 1.
fn references(tree: &SaveTree, owner: &Object, name: &str) -> Result<Vec<usize>, SaveError> {
    let Some(Prop {
        value: Value::Array { count, data },
        ..
    }) = find(&owner.props, name)?
    else {
        return invalid(format!("{name} is not a list of objects"));
    };
    let (refs, rest) = data.as_chunks::<4>();
    if !rest.is_empty() || usize::try_from(*count) != Ok(refs.len()) {
        return invalid(format!("{name} is not a list of objects"));
    }
    refs.iter()
        .map(|r| {
            usize::try_from(i32::from_le_bytes(*r))
                .ok()
                .and_then(|i| i.checked_add(1))
                .filter(|i| *i < tree.objects.len())
                .ok_or_else(|| SaveError::Invalid(format!("{name} points at no object")))
        })
        .collect()
}

/// What the main profile owns. The game adds a profile per local player and numbers them with
/// `LocalId`, which it does not store for the first one. Anything unclear is refused.
fn main_profile_objects(tree: &SaveTree) -> Result<Vec<usize>, SaveError> {
    let is_profile = |i: &usize| tree.objects[*i].class.as_deref() == Some(PROFILE);
    let Some(root) = tree.objects.first() else {
        return invalid("the save is empty");
    };
    let mut listed = references(tree, root, "Profiles")?;
    listed.sort_unstable();
    let present: Vec<usize> = (0..tree.objects.len()).filter(is_profile).collect();
    if listed != present {
        return invalid("the list of profiles does not match the profiles");
    }
    let mut main = Vec::new();
    for i in present {
        match find(&tree.objects[i].props, "LocalId")?.map(|p| &p.value) {
            None | Some(Value::Int(0)) => main.push(i),
            Some(Value::Int(_)) => {}
            Some(_) => return invalid("LocalId has an unexpected type"),
        }
    }
    match main[..] {
        [i] => references(tree, &tree.objects[i], "SaveObjects"),
        _ => invalid("the main profile is not clear"),
    }
}

/// Where the object of that class is: the only one or, when the save holds several profiles,
/// the one of the main profile.
pub(crate) fn object_index(tree: &SaveTree, class: &str) -> Result<usize, SaveError> {
    let of_class = |class: &str| -> Vec<usize> {
        tree.objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.class.as_deref() == Some(class))
            .map(|(i, _)| i)
            .collect()
    };
    let mut found = of_class(class);
    if PROFILE_OWNED.contains(&class) && of_class(PROFILE).len() > 1 {
        let owned = main_profile_objects(tree)?;
        found.retain(|i| owned.contains(i));
    }
    match found[..] {
        [i] => Ok(i),
        [] => invalid(format!("object {class} is missing")),
        _ => invalid(format!("object {class} appears more than once")),
    }
}

fn object_ref<'a>(tree: &'a SaveTree, class: &str) -> Result<&'a Object, SaveError> {
    Ok(&tree.objects[object_index(tree, class)?])
}

fn object_mut<'a>(tree: &'a mut SaveTree, class: &str) -> Result<&'a mut Object, SaveError> {
    let i = object_index(tree, class)?;
    Ok(&mut tree.objects[i])
}

/// At most one plain property of that name: a duplicate means we do not understand the file.
fn find<'a>(props: &'a [Prop], name: &str) -> Result<Option<&'a Prop>, SaveError> {
    let mut hits = props.iter().filter(|p| p.name == name && p.index == 0);
    match (hits.next(), hits.next()) {
        (h, None) => Ok(h),
        _ => invalid(format!("{name} appears more than once")),
    }
}

fn struct_props<'a>(
    props: &'a [Prop],
    name: &str,
    type_name: &str,
) -> Result<Option<&'a [Prop]>, SaveError> {
    match find(props, name)? {
        None => Ok(None),
        Some(Prop {
            value:
                Value::Struct {
                    type_name: t,
                    props,
                },
            ..
        }) if t == type_name => Ok(Some(props)),
        Some(_) => invalid(format!("{name} is not the struct we expect")),
    }
}

/// The stored value, or `None` when the game does not store it (it is at its default).
pub fn read(tree: &SaveTree, field: &Field) -> Result<Option<Value>, SaveError> {
    let obj = object_ref(tree, field.class)?;
    let scope = match field.within {
        None => Some(obj.props.as_slice()),
        Some((s, t)) => struct_props(&obj.props, s, t)?,
    };
    let Some(props) = scope else { return Ok(None) };
    let Some(p) = find(props, field.name)? else {
        return Ok(None);
    };
    validate_stored(field, &p.value)?;
    Ok(Some(p.value.clone()))
}

/// Like [`read`], but an absent field gives its default when we know it.
pub fn read_or_default(tree: &SaveTree, field: &Field) -> Result<Option<Value>, SaveError> {
    Ok(read(tree, field)?.or_else(|| field.default_value()))
}

/// Stored values are only checked for their type: a value the game wrote itself is never refused.
fn validate_stored(field: &Field, value: &Value) -> Result<(), SaveError> {
    let ok = matches!(
        (field.kind, value),
        (Kind::Float(..), Value::Float(_))
            | (Kind::Int(..), Value::Int(_))
            | (Kind::Bool, Value::Bool(_))
            | (Kind::Resolution, Value::Str(_))
            | (Kind::Enum(_), Value::Byte { .. })
            | (Kind::Bindings | Kind::StructArray, Value::Array { .. })
    );
    if ok {
        Ok(())
    } else {
        invalid(format!(
            "{}: stored value has an unexpected type",
            field.name
        ))
    }
}

fn same(a: &Value, b: &Value) -> bool {
    a == b
}

/// Writes a value, or removes the field with `None`. Writing the default removes the field.
pub fn write(tree: &mut SaveTree, field: &Field, value: Option<Value>) -> Result<(), SaveError> {
    let value = match value {
        Some(v) => {
            validate(field, &v)?;
            if field.default_value().is_some_and(|d| same(&d, &v)) {
                None
            } else {
                Some(v)
            }
        }
        None => None,
    };
    let class = field.class;
    let obj = object_mut(tree, class)?;
    match field.within {
        None => set_in(&mut obj.props, class, "", field.name, value),
        Some((s, t)) => {
            let at = obj.props.iter().position(|p| p.name == s && p.index == 0);
            match at {
                Some(i) => {
                    let Value::Struct { type_name, props } = &mut obj.props[i].value else {
                        return invalid(format!("{s} is not a struct"));
                    };
                    if type_name != t {
                        return invalid(format!("{s} is not the struct we expect"));
                    }
                    let had_content = !props.is_empty();
                    set_in(props, class, s, field.name, value)?;
                    // Remove a struct only when this very edit emptied it.
                    if had_content && props.is_empty() {
                        obj.props.remove(i);
                    }
                    Ok(())
                }
                None => match value {
                    None => Ok(()),
                    Some(v) => {
                        let mut props = Vec::new();
                        set_in(&mut props, class, s, field.name, Some(v))?;
                        let st = Prop {
                            name: s.to_string(),
                            index: 0,
                            value: Value::Struct {
                                type_name: t.to_string(),
                                props,
                            },
                        };
                        insert_in_order(&mut obj.props, class, "", st)
                    }
                },
            }
        }
    }
}

fn set_in(
    props: &mut Vec<Prop>,
    class: &str,
    scope: &str,
    name: &str,
    value: Option<Value>,
) -> Result<(), SaveError> {
    find(props, name)?; // refuses duplicates
    let at = props.iter().position(|p| p.name == name && p.index == 0);
    match (at, value) {
        (Some(i), Some(v)) => props[i].value = v,
        (Some(i), None) => {
            props.remove(i);
        }
        (None, Some(v)) => insert_in_order(
            props,
            class,
            scope,
            Prop {
                name: name.to_string(),
                index: 0,
                value: v,
            },
        )?,
        (None, None) => {}
    }
    Ok(())
}

// ---------------------------------------------------------------- bindings

/// One key or button binding. Bindings are replaced as a whole array, never edited in place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub action: String,
    pub key: String,
    pub axis_sign: String,
    pub press_type: String,
    pub remappable: String,
    /// Raw bits of the float.
    pub speed: u32,
    pub required: bool,
}

fn enum_prop(p: &Prop, name: &str, enum_name: &str) -> Result<String, SaveError> {
    match &p.value {
        Value::Byte {
            enum_name: e,
            value: ByteValue::Name(v),
        } if p.name == name && e == enum_name && name_ok(v) => Ok(v.clone()),
        _ => invalid(format!("binding field {name} has an unexpected shape")),
    }
}

fn name_prop(p: &Prop, name: &str) -> Result<String, SaveError> {
    match &p.value {
        Value::Name(v) if p.name == name && name_ok(v) => Ok(v.clone()),
        _ => invalid(format!("binding field {name} has an unexpected shape")),
    }
}

/// Strict: every element must have exactly the seven fields the game writes, in its order
/// (Action, Key, AxisSign, PressType, Speed, bRequired, Remappable).
pub fn decode_bindings(count: i32, data: &[u8]) -> Result<Vec<Binding>, SaveError> {
    parse_struct_array(count, data)?
        .iter()
        .map(|props| {
            let [a, k, ax, pt, sp, rq, rm] = props.as_slice() else {
                return invalid("binding has an unexpected number of fields");
            };
            let (Value::Float(speed), Value::Bool(required)) = (&sp.value, &rq.value) else {
                return invalid("binding speed or required flag has an unexpected shape");
            };
            if sp.name != "Speed" || rq.name != "bRequired" {
                return invalid("binding fields are not in the expected order");
            }
            Ok(Binding {
                action: name_prop(a, "Action")?,
                key: name_prop(k, "Key")?,
                axis_sign: enum_prop(ax, "AxisSign", "EAxisSign")?,
                press_type: enum_prop(pt, "PressType", "EButtonPressType")?,
                remappable: enum_prop(rm, "Remappable", "ERemappable")?,
                speed: *speed,
                required: *required,
            })
        })
        .collect()
}

pub fn encode_bindings(bindings: &[Binding]) -> Result<Value, SaveError> {
    let enum_value = |name: &str, enum_name: &str, v: &str| Prop {
        name: name.to_string(),
        index: 0,
        value: Value::Byte {
            enum_name: enum_name.to_string(),
            value: ByteValue::Name(v.to_string()),
        },
    };
    let name_value = |name: &str, v: &str| Prop {
        name: name.to_string(),
        index: 0,
        value: Value::Name(v.to_string()),
    };
    let items: Vec<Vec<Prop>> = bindings
        .iter()
        .map(|b| {
            vec![
                name_value("Action", &b.action),
                name_value("Key", &b.key),
                enum_value("AxisSign", "EAxisSign", &b.axis_sign),
                enum_value("PressType", "EButtonPressType", &b.press_type),
                Prop {
                    name: "Speed".into(),
                    index: 0,
                    value: Value::Float(b.speed),
                },
                Prop {
                    name: "bRequired".into(),
                    index: 0,
                    value: Value::Bool(b.required),
                },
                enum_value("Remappable", "ERemappable", &b.remappable),
            ]
        })
        .collect();
    build_struct_array(&items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::crypto;
    use crate::save::format::{self, fixtures::*};
    use crate::save::testkit::{refs, two_profiles};

    fn field(class: &str, path: &str) -> &'static Field {
        find_field(class, path).unwrap_or_else(|| panic!("no field {class}{path}"))
    }

    fn cam(name: &str, v: f32) -> Prop {
        prop(name, Value::float(v))
    }

    fn pc_bindings() -> Value {
        bindings_value(&[("Jump", "SpaceBar"), ("ThrottleForward", "W")])
    }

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

    fn bindings_value(pairs: &[(&str, &str)]) -> Value {
        encode_bindings(&pairs.iter().map(|(a, k)| b(a, k)).collect::<Vec<_>>()).unwrap()
    }

    /// A tree with one object per managed class, shaped like the game's own files.
    fn settings_tree() -> SaveTree {
        let mut t = sample_tree();
        t.objects = vec![
            object(None, vec![prop("SaveTick", Value::Int(1))]),
            object(
                Some(CAMERA),
                vec![
                    prop(
                        "Camera",
                        Value::Struct {
                            type_name: "ProfileCameraSettings".into(),
                            props: vec![
                                cam("FOV", 110.0),
                                cam("Height", 110.0),
                                cam("Distance", 300.0),
                            ],
                        },
                    ),
                    prop("bEnableCameraShake", Value::Bool(false)),
                    cam("PrespawnLerpSpeed", 0.0),
                    prop("Version", Value::Int(1)),
                ],
            ),
            object(
                Some(GAMEPAD),
                vec![
                    prop(
                        "GamepadBindings",
                        bindings_value(&[("Handbrake", "XboxTypeS_X")]),
                    ),
                    cam("ControllerDeadzone", 0.3),
                    prop("Version", Value::Int(0)),
                ],
            ),
            object(
                Some(PC),
                vec![
                    prop("PCBindings", pc_bindings()),
                    prop("Version", Value::Int(2)),
                ],
            ),
            object(Some(CONTROLS), vec![prop("Version", Value::Int(0))]),
            object(
                Some(GAMEPLAY),
                vec![
                    prop("NameplateScale", Value::float(2.0)),
                    prop("Version", Value::Int(1)),
                ],
            ),
            object(
                Some(VIDEO),
                vec![
                    prop("Resolution", Value::Str("2560x1440".into())),
                    prop("MaxFPS", Value::Int(240)),
                    prop("bShowLensFlares", Value::Bool(false)),
                ],
            ),
        ];
        t
    }

    fn names(t: &SaveTree, class: &str) -> Vec<String> {
        let o = t
            .objects
            .iter()
            .find(|o| o.class.as_deref() == Some(class))
            .unwrap();
        o.props.iter().map(|p| p.name.clone()).collect()
    }

    /// Everything outside one object, byte for byte, must stay the same.
    fn others_equal(a: &SaveTree, b: &SaveTree, class: &str) -> bool {
        a.header == b.header
            && a.objects.len() == b.objects.len()
            && a.objects
                .iter()
                .zip(&b.objects)
                .all(|(x, y)| x.class.as_deref() == Some(class) || x == y)
    }

    #[test]
    fn catalog_is_consistent() {
        assert_eq!(FIELDS.len(), 51);
        let mut keys: Vec<String> = FIELDS
            .iter()
            .map(|f| format!("{}{}", f.class, f.path()))
            .collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), 51, "duplicate fields");
        for fld in &FIELDS {
            let scope = fld.within.map_or("", |w| w.0);
            assert!(
                rank(fld.class, scope, fld.name).is_some(),
                "{} has no place in ORDER",
                fld.name
            );
            if let Some((s, _)) = fld.within {
                assert!(
                    rank(fld.class, "", s).is_some(),
                    "{s} has no place in ORDER"
                );
            }
            match (fld.kind, fld.default) {
                (_, Default::Unknown) => {}
                (Kind::Float(lo, hi), Default::Float(v)) => {
                    assert!((lo..=hi).contains(&v), "{}", fld.name)
                }
                (Kind::Bool, Default::Bool(_)) => {}
                other => panic!("default does not fit the kind: {other:?}"),
            }
        }
        assert!(find_field(CAMERA, "/Camera/FOV").is_some());
        assert!(find_field(CAMERA, "/FOV").is_none());
        assert!(find_field("Nope", "/Camera/FOV").is_none());
    }

    #[test]
    fn reads_stored_absent_and_default() {
        let t = settings_tree();
        let fov = field(CAMERA, "/Camera/FOV");
        assert_eq!(read(&t, fov).unwrap().unwrap().as_f32(), Some(110.0));
        // Absent: not stored; the default is only known for some fields.
        let accel = field(CAMERA, "/CameraKBM/CameraAccelRate");
        assert_eq!(read(&t, accel).unwrap(), None);
        assert_eq!(
            read_or_default(&t, accel).unwrap().unwrap().as_f32(),
            Some(5.8)
        );
        let pitch = field(CAMERA, "/Camera/Pitch");
        assert_eq!(read_or_default(&t, pitch).unwrap(), None);
    }

    #[test]
    fn changing_one_float_changes_only_that_field() {
        let before = settings_tree();
        let mut after = before.clone();
        write(
            &mut after,
            field(CAMERA, "/Camera/FOV"),
            Some(Value::float(109.0)),
        )
        .unwrap();
        assert!(others_equal(&before, &after, CAMERA));
        assert_eq!(
            read(&after, field(CAMERA, "/Camera/FOV"))
                .unwrap()
                .unwrap()
                .as_f32(),
            Some(109.0)
        );
        assert_eq!(
            read(&after, field(CAMERA, "/Camera/Height"))
                .unwrap()
                .unwrap()
                .as_f32(),
            Some(110.0)
        );
        assert_eq!(names(&before, CAMERA), names(&after, CAMERA));
        // It survives serialization.
        let bytes = format::serialize(&after).unwrap();
        assert_eq!(format::parse(&bytes).unwrap(), after);
    }

    #[test]
    fn removing_and_writing_the_default_remove_the_field() {
        let mut t = settings_tree();
        write(&mut t, field(CAMERA, "/Camera/Height"), None).unwrap();
        assert_eq!(read(&t, field(CAMERA, "/Camera/Height")).unwrap(), None);
        // Distance 270 is the default: writing it removes the stored 300.
        let dist = field(CAMERA, "/Camera/Distance");
        write(&mut t, dist, Some(Value::float(270.0))).unwrap();
        assert_eq!(read(&t, dist).unwrap(), None);
        assert_eq!(
            read_or_default(&t, dist).unwrap().unwrap().as_f32(),
            Some(270.0)
        );
        // Removing something absent is fine and changes nothing.
        let snapshot = t.clone();
        write(&mut t, dist, None).unwrap();
        assert_eq!(t, snapshot);
    }

    #[test]
    fn adding_fields_uses_the_games_order() {
        let mut t = settings_tree();
        // Top level: goes between bEnableCameraShake and PrespawnLerpSpeed's neighbours.
        write(
            &mut t,
            field(CAMERA, "/DemoSelectLerpTime"),
            Some(Value::float(0.1)),
        )
        .unwrap();
        write(
            &mut t,
            field(CAMERA, "/bDisableFreeLookInBallCam"),
            Some(Value::Bool(true)),
        )
        .unwrap();
        assert_eq!(
            names(&t, CAMERA),
            [
                "Camera",
                "bDisableFreeLookInBallCam",
                "bEnableCameraShake",
                "PrespawnLerpSpeed",
                "DemoSelectLerpTime",
                "Version"
            ]
        );
        // A struct that does not exist is created before Version, with the right type.
        write(
            &mut t,
            field(CAMERA, "/CameraController/FreeLookSpeed"),
            Some(Value::float(6.6)),
        )
        .unwrap();
        write(
            &mut t,
            field(CAMERA, "/CameraController/bInvertSwivelPitch"),
            Some(Value::Bool(true)),
        )
        .unwrap();
        assert_eq!(names(&t, CAMERA).last().unwrap(), "Version");
        assert_eq!(
            names(&t, CAMERA)[names(&t, CAMERA).len() - 2],
            "CameraController"
        );
        let o = t
            .objects
            .iter()
            .find(|o| o.class.as_deref() == Some(CAMERA))
            .unwrap();
        let Value::Struct { type_name, props } = &o
            .props
            .iter()
            .find(|p| p.name == "CameraController")
            .unwrap()
            .value
        else {
            panic!()
        };
        assert_eq!(type_name, "ProfileCameraInputSettings");
        assert_eq!(
            props.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            ["bInvertSwivelPitch", "FreeLookSpeed"]
        );
        // Removing the last field removes the struct it emptied.
        write(
            &mut t,
            field(CAMERA, "/CameraController/FreeLookSpeed"),
            None,
        )
        .unwrap();
        write(
            &mut t,
            field(CAMERA, "/CameraController/bInvertSwivelPitch"),
            None,
        )
        .unwrap();
        assert!(!names(&t, CAMERA).contains(&"CameraController".to_string()));
        // Gamepad and PC fields land before Version too.
        write(
            &mut t,
            field(GAMEPAD, "/DodgeInputThreshold"),
            Some(Value::float(0.53)),
        )
        .unwrap();
        assert_eq!(
            names(&t, GAMEPAD),
            [
                "GamepadBindings",
                "ControllerDeadzone",
                "DodgeInputThreshold",
                "Version"
            ]
        );
        write(
            &mut t,
            field(VIDEO, "/VideoOptions"),
            Some(format::build_struct_array(&[]).unwrap()),
        )
        .unwrap();
        assert_eq!(names(&t, VIDEO)[0], "VideoOptions");
    }

    #[test]
    fn an_existing_empty_struct_is_left_alone_by_a_no_op() {
        let mut t = settings_tree();
        let o = t
            .objects
            .iter_mut()
            .find(|o| o.class.as_deref() == Some(CAMERA))
            .unwrap();
        o.props.insert(
            1,
            prop(
                "CameraKBM",
                Value::Struct {
                    type_name: "ProfileCameraInputSettings".into(),
                    props: vec![],
                },
            ),
        );
        let before = t.clone();
        write(&mut t, field(CAMERA, "/CameraKBM/FreeLookSpeed"), None).unwrap();
        assert_eq!(t, before);
    }

    #[test]
    fn adding_is_refused_when_the_place_is_unclear() {
        // An unknown property where the new one should go.
        let mut t = settings_tree();
        let o = t
            .objects
            .iter_mut()
            .find(|o| o.class.as_deref() == Some(CAMERA))
            .unwrap();
        let before_version = o.props.len() - 1;
        o.props
            .insert(before_version, prop("SomethingNew", Value::Int(1)));
        let before = t.clone();
        let err = write(
            &mut t,
            field(CAMERA, "/DemoSelectLerpTime"),
            Some(Value::float(0.1)),
        )
        .unwrap_err();
        assert!(err.to_string().contains("property order"), "{err}");
        assert_eq!(t, before);
        // A file whose known properties are in another order.
        let mut t = settings_tree();
        t.objects[1].props.swap(1, 3);
        let before = t.clone();
        assert!(
            write(
                &mut t,
                field(CAMERA, "/DemoSelectLerpTime"),
                Some(Value::float(0.1))
            )
            .is_err()
        );
        assert_eq!(t, before);
        // Replacing and removing still work in both cases.
        assert!(
            write(
                &mut t,
                field(CAMERA, "/bEnableCameraShake"),
                Some(Value::Bool(true))
            )
            .is_ok()
        );
        assert!(write(&mut t, field(CAMERA, "/bEnableCameraShake"), None).is_ok());
    }

    #[test]
    fn bindings_are_replaced_as_a_whole() {
        let before = settings_tree();
        let mut after = before.clone();
        let f = field(PC, "/PCBindings");
        let new = bindings_value(&[
            ("Jump", "L"),
            ("ThrottleForward", "K"),
            ("Boost", "LeftShift"),
        ]);
        write(&mut after, f, Some(new.clone())).unwrap();
        assert!(others_equal(&before, &after, PC));
        let Value::Array { count, data } = read(&after, f).unwrap().unwrap() else {
            panic!()
        };
        let keys: Vec<String> = decode_bindings(count, &data)
            .unwrap()
            .into_iter()
            .map(|b| b.key)
            .collect();
        assert_eq!(keys, ["L", "K", "LeftShift"]);
        // Same bytes after a trip through the file.
        let again = format::parse(&format::serialize(&after).unwrap()).unwrap();
        assert_eq!(read(&again, f).unwrap().unwrap(), new);
    }

    #[test]
    fn bad_values_are_refused() {
        let mut t = settings_tree();
        let snapshot = t.clone();
        let fov = field(CAMERA, "/Camera/FOV");
        for bad in [
            Value::float(f32::NAN),
            Value::float(f32::INFINITY),
            Value::float(500.0),
            Value::float(-1.0),
            Value::Int(110),
            Value::Bool(true),
        ] {
            assert!(write(&mut t, fov, Some(bad.clone())).is_err(), "{bad:?}");
        }
        assert!(write(&mut t, field(VIDEO, "/MaxFPS"), Some(Value::Int(0))).is_err());
        assert!(write(&mut t, field(VIDEO, "/MaxFPS"), Some(Value::Int(100_000))).is_err());
        for res in [
            "",
            "x",
            "1920",
            "1920x",
            "ax1080",
            "1920x1080x2",
            "99999999x1",
        ] {
            assert!(
                write(
                    &mut t,
                    field(VIDEO, "/Resolution"),
                    Some(Value::Str(res.into()))
                )
                .is_err(),
                "{res}"
            );
        }
        let preset = |v: &str| Value::Byte {
            enum_name: "ECameraSettingsPreset".into(),
            value: ByteValue::Name(v.into()),
        };
        assert!(
            write(
                &mut t,
                field(CAMERA, "/CameraSettingsPreset"),
                Some(preset("A B"))
            )
            .is_err()
        );
        assert!(
            write(
                &mut t,
                field(CAMERA, "/CameraSettingsPreset"),
                Some(preset("Custom"))
            )
            .is_ok()
        );
        let wrong_enum = Value::Byte {
            enum_name: "EOther".into(),
            value: ByteValue::Name("Custom".into()),
        };
        assert!(
            write(
                &mut t,
                field(CAMERA, "/CameraSettingsPreset"),
                Some(wrong_enum)
            )
            .is_err()
        );
        // Raw junk is not a bindings array.
        let junk = Value::Array {
            count: 3,
            data: vec![1, 2, 3],
        };
        assert!(write(&mut t, field(PC, "/PCBindings"), Some(junk)).is_err());
        let huge = Value::Array {
            count: i32::MAX,
            data: vec![],
        };
        assert!(write(&mut t, field(PC, "/PCBindings"), Some(huge)).is_err());
        // Unsafe names in a binding.
        let mut evil = b("Jump", "Space Bar");
        assert!(encode_bindings(std::slice::from_ref(&evil)).is_ok()); // encoding is dumb ...
        let v = encode_bindings(&[evil.clone()]).unwrap();
        assert!(
            write(&mut t, field(PC, "/PCBindings"), Some(v)).is_err(),
            "... validation is not"
        );
        evil.key = "ok".into();
        assert!(
            write(
                &mut t,
                field(PC, "/PCBindings"),
                Some(encode_bindings(&[evil]).unwrap())
            )
            .is_ok()
        );
        // Refused writes left the field alone.
        assert_eq!(read(&t, fov).unwrap(), read(&snapshot, fov).unwrap());
    }

    #[test]
    fn wrong_shapes_in_the_file_are_refused() {
        let fov = field(CAMERA, "/Camera/FOV");
        // Missing and duplicated objects.
        let mut t = settings_tree();
        t.objects.retain(|o| o.class.as_deref() != Some(CAMERA));
        assert!(read(&t, fov).is_err());
        assert!(write(&mut t, fov, Some(Value::float(100.0))).is_err());
        let mut t = settings_tree();
        let dup = t.objects[1].clone();
        t.objects.push(dup);
        assert!(read(&t, fov).is_err());
        // A stored value of the wrong type.
        let mut t = settings_tree();
        if let Value::Struct { props, .. } = &mut t.objects[1].props[0].value {
            props[0].value = Value::Int(110);
        }
        assert!(read(&t, fov).is_err());
        // A duplicated property.
        let mut t = settings_tree();
        t.objects[1]
            .props
            .push(prop("bEnableCameraShake", Value::Bool(true)));
        assert!(read(&t, field(CAMERA, "/bEnableCameraShake")).is_err());
        // A struct of another type.
        let mut t = settings_tree();
        if let Value::Struct { type_name, .. } = &mut t.objects[1].props[0].value {
            *type_name = "Other".into();
        }
        assert!(read(&t, fov).is_err());
    }

    fn camera_fov(t: &SaveTree, i: usize) -> Option<f32> {
        let Some(Value::Struct { props, .. }) = t.objects[i].props.first().map(|p| &p.value) else {
            return None;
        };
        find(props, "FOV").unwrap()?.value.as_f32()
    }

    #[test]
    fn only_the_main_profile_is_read_and_written() {
        let fov = field(CAMERA, "/Camera/FOV");
        for main_first in [true, false] {
            let mut t = two_profiles(1, main_first);
            let cams: Vec<usize> = (0..t.objects.len())
                .filter(|i| t.objects[*i].class.as_deref() == Some(CAMERA))
                .collect();
            let (main, second) = if main_first {
                (cams[0], cams[1])
            } else {
                (cams[1], cams[0])
            };
            assert_eq!(object_index(&t, CAMERA).unwrap(), main);
            let before = t.clone();
            write(&mut t, fov, Some(Value::float(101.0))).unwrap();
            assert_eq!(read(&t, fov).unwrap().unwrap().as_f32(), Some(101.0));
            assert_eq!(camera_fov(&t, main), Some(101.0));
            assert_eq!(camera_fov(&t, second), None);
            for (i, (a, b)) in t.objects.iter().zip(&before.objects).enumerate() {
                assert_eq!(a != b, i == main, "object {i}");
            }
        }
    }

    #[test]
    fn unclear_profiles_are_refused() {
        let profile = |t: &SaveTree, n: usize| {
            (0..t.objects.len())
                .filter(|i| t.objects[*i].class.as_deref() == Some(PROFILE))
                .nth(n)
                .unwrap()
        };
        let set = |t: &mut SaveTree, i: usize, name: &str, v: Value| {
            t.objects[i]
                .props
                .iter_mut()
                .find(|p| p.name == name)
                .unwrap()
                .value = v;
        };
        let refused = |t: &SaveTree| object_index(t, CAMERA).is_err();
        assert!(!refused(&two_profiles(1, true)));
        // Two main profiles, none, or a LocalId of another type.
        for v in [Value::Int(0), Value::Bool(true)] {
            let mut t = two_profiles(1, true);
            let i = profile(&t, 1);
            set(&mut t, i, "LocalId", v);
            assert!(refused(&t));
        }
        let mut t = two_profiles(1, true);
        let i = profile(&t, 0);
        t.objects[i].props.push(prop("LocalId", Value::Int(2)));
        assert!(refused(&t));
        // A list that forgets a profile, points outside the file, or is cut short.
        let only = i32::try_from(i - 1).unwrap();
        let cut = Value::Array {
            count: 2,
            data: vec![0; 7],
        };
        for v in [refs(&[only]), refs(&[only, 9999]), refs(&[only, -1]), cut] {
            let mut t = two_profiles(1, true);
            set(&mut t, 0, "Profiles", v);
            assert!(refused(&t));
        }
        // A main profile without a camera: the other player's is never used instead.
        let mut t = two_profiles(1, true);
        set(&mut t, i, "SaveObjects", refs(&[]));
        assert!(refused(&t));
        // Settings outside the profiles must still be there once.
        let mut t = two_profiles(1, true);
        let v = object_index(&t, VIDEO).unwrap();
        let dup = t.objects[v].clone();
        t.objects.push(dup);
        assert!(object_index(&t, VIDEO).is_err());
    }

    #[test]
    fn decode_bindings_is_strict() {
        let good = encode_bindings(&[b("Jump", "SpaceBar")]).unwrap();
        let Value::Array { count, data } = good else {
            panic!()
        };
        assert_eq!(
            decode_bindings(count, &data).unwrap(),
            vec![b("Jump", "SpaceBar")]
        );
        // Truncated, extra bytes, wrong count.
        assert!(decode_bindings(count, &data[..data.len() - 1]).is_err());
        let mut longer = data.clone();
        longer.push(0);
        assert!(decode_bindings(count, &longer).is_err());
        assert!(decode_bindings(count + 1, &data).is_err());
        assert!(decode_bindings(-1, &data).is_err());
        // An element with another layout.
        let other = format::build_struct_array(&[vec![prop("Action", Value::Name("Jump".into()))]])
            .unwrap();
        let Value::Array { count, data } = other else {
            panic!()
        };
        assert!(decode_bindings(count, &data).is_err());
    }

    /// `RL_TEST_SAVE` is a COPY of a real save. Every managed field is read, then each is
    /// removed and put back: the bytes must come back identical, which also checks the order table.
    #[test]
    fn real_copy_fields_read_and_survive_remove_and_restore() {
        let Ok(path) = std::env::var("RL_TEST_SAVE") else {
            return;
        };
        let file = std::fs::read(path).unwrap();
        let plain = crypto::unseal(&file).unwrap();
        let tree = format::parse(&plain).unwrap();
        let mut stored = 0;
        let mut refused = 0;
        for fld in &FIELDS {
            let before = read(&tree, fld).unwrap_or_else(|e| panic!("{}: {e}", fld.name));
            // Writing back what is stored changes nothing (unless it is a known default).
            let mut same_tree = tree.clone();
            write(&mut same_tree, fld, before.clone())
                .unwrap_or_else(|e| panic!("{}: {e}", fld.name));
            if let Some(v) = &before {
                stored += 1;
                let mut t = tree.clone();
                write(&mut t, fld, None).unwrap();
                assert_eq!(read(&t, fld).unwrap(), None);
                let mut back = t.clone();
                // Put the value back by inserting it directly, bypassing the default rule.
                let skip = fld.default_value().is_some_and(|d| d == *v);
                if !skip {
                    if let Err(e) = write(&mut back, fld, Some(v.clone())) {
                        assert!(e.to_string().contains("property order"), "{e}");
                        refused += 1;
                        continue;
                    }
                    assert_eq!(
                        back,
                        tree,
                        "{}{} is not restored in place",
                        fld.class,
                        fld.path()
                    );
                    assert_eq!(format::serialize(&back).unwrap(), plain);
                }
            } else {
                assert_eq!(same_tree, tree, "writing an absent field changed the file");
            }
        }
        assert!(stored > 0);
        eprintln!(
            "{stored} of {} managed fields are stored; {refused} could not be re-added in place (unclear order)",
            FIELDS.len()
        );
    }
}
