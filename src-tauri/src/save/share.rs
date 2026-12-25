//! Share codes: a preset as one line of text, `RLSM1-XXXX-XXXX-...` (Crockford Base32).
//!
//! A code is untrusted input, like a preset file. It is length-limited before anything is read,
//! must carry the version we know, and must pass a CRC-32 before a single field is parsed. Every
//! value is then checked against its field: unknown or repeated fields cannot exist (the layout is
//! fixed), floats must be finite, numbers outside the game's range are clamped (and reported),
//! names must be plain identifiers. Importing only ever makes a preset file; nothing is applied.
//!
//! Layout of the payload (all numbers little endian):
//! `format u8 (=1)`, one `i32` per game object version (`-1` = none), `categories u8` (bit per
//! `category::ALL`), then, for every managed field of those categories in `FIELDS` order:
//! `present u8 (0 default / 1 value)` and the value for its kind. The last 4 bytes are the CRC-32 of
//! everything before. Changing `FIELDS` changes the layout: bump `PREFIX` and `FORMAT` together
//! (the test `the_field_table_is_pinned` fails to remind you).

use super::category::{self, Category};
use super::format::{ByteValue, Value};
use super::guard::VERSIONS;
use super::settings::{self, Binding, Field, Kind};

pub const PREFIX: &str = "RLSM1";
const FORMAT: u8 = 1;
/// Longest code we read, in characters (groups and dashes included).
pub const MAX_CHARS: usize = 6000;
const MAX_BINDINGS: usize = 200;
const MAX_ARRAY_BYTES: usize = 4096;
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub type Edits = Vec<(&'static Field, Option<Value>)>;

/// A value that was outside the game's range and was set to the nearest limit.
#[derive(Debug, Clone)]
pub struct Clamp {
    pub field: &'static Field,
    pub from: String,
    pub to: String,
}

#[derive(Debug)]
pub struct Contents {
    pub categories: Vec<Category>,
    pub edits: Edits,
    pub clamped: Vec<Clamp>,
    /// Characters of the code as read (spaces and dashes not counted).
    pub chars: usize,
}

// ---------------------------------------------------------------- checksum and Base32

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn to_base32(bytes: &[u8]) -> String {
    let mut out = String::new();
    let (mut acc, mut bits) = (0u32, 0u32);
    for &b in bytes {
        acc = (acc << 8) | u32::from(b);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(char::from(ALPHABET[((acc >> bits) & 31) as usize]));
        }
    }
    if bits > 0 {
        out.push(char::from(ALPHABET[((acc << (5 - bits)) & 31) as usize]));
    }
    out
}

fn from_base32(text: &str) -> Result<Vec<u8>, String> {
    let (mut acc, mut bits) = (0u32, 0u32);
    let mut out = Vec::new();
    for c in text.chars() {
        let c = match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        };
        let Some(v) = ALPHABET.iter().position(|&a| char::from(a) == c) else {
            return Err("The code has a character that cannot be in a code. Codes use digits and letters, without I, L, O and U.".into());
        };
        acc = (acc << 5) | v as u32;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xFF) as u8);
        }
    }
    // What is left must be padding (fewer than 5 bits, all zero), or the code lost or gained characters.
    if bits >= 5 || (acc & ((1 << bits) - 1)) != 0 {
        return Err("The code is incomplete or has an extra character. Copy it again.".into());
    }
    Ok(out)
}

fn grouped(raw: &str) -> String {
    let groups: Vec<&str> = raw
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).unwrap_or(""))
        .collect();
    format!("{PREFIX}-{}", groups.join("-"))
}

// ---------------------------------------------------------------- writing a code

fn put_str(out: &mut Vec<u8>, s: &str) -> Result<(), String> {
    let n = u8::try_from(s.len()).map_err(|_| "a name in the preset is too long".to_string())?;
    out.push(n);
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

fn category_mask(cats: &[Category]) -> u8 {
    category::ALL
        .iter()
        .enumerate()
        .filter(|(_, c)| cats.contains(c))
        .fold(0, |m, (i, _)| m | (1 << i))
}

fn payload(
    cats: &[Category],
    edits: &[(&'static Field, Option<Value>)],
) -> Result<Vec<u8>, String> {
    if cats.is_empty() {
        return Err("pick at least one category".into());
    }
    let mut out = vec![FORMAT];
    for (_, v) in VERSIONS {
        out.extend_from_slice(&v.unwrap_or(-1).to_le_bytes());
    }
    out.push(category_mask(cats));
    for field in settings::FIELDS
        .iter()
        .filter(|f| cats.contains(&Category::of(f)))
    {
        let Some((_, value)) = edits.iter().find(|(f, _)| std::ptr::eq(*f, field)) else {
            return Err(format!("the preset has no value for {}", field.name));
        };
        let Some(v) = value else {
            out.push(0);
            continue;
        };
        out.push(1);
        match (field.kind, v) {
            (Kind::Float(..), Value::Float(bits)) => out.extend_from_slice(&bits.to_le_bytes()),
            (Kind::Int(..), Value::Int(i)) => out.extend_from_slice(&i.to_le_bytes()),
            (Kind::Bool, Value::Bool(b)) => out.push(u8::from(*b)),
            (Kind::Resolution, Value::Str(s)) => put_str(&mut out, s)?,
            (
                Kind::Enum(_),
                Value::Byte {
                    enum_name,
                    value: ByteValue::Name(n),
                },
            ) => {
                put_str(&mut out, enum_name)?;
                put_str(&mut out, n)?;
            }
            (Kind::Bindings, Value::Array { count, data }) => {
                let list = settings::decode_bindings(*count, data).map_err(|e| e.to_string())?;
                let n = u16::try_from(list.len()).map_err(|_| "too many bindings".to_string())?;
                out.extend_from_slice(&n.to_le_bytes());
                for b in &list {
                    for s in [
                        &b.action,
                        &b.key,
                        &b.axis_sign,
                        &b.press_type,
                        &b.remappable,
                    ] {
                        put_str(&mut out, s)?;
                    }
                    out.extend_from_slice(&b.speed.to_le_bytes());
                    out.push(u8::from(b.required));
                }
            }
            (Kind::StructArray, Value::Array { count, data }) => {
                let n = u16::try_from(data.len() + 4)
                    .map_err(|_| "an option list is too long".to_string())?;
                out.extend_from_slice(&n.to_le_bytes());
                out.extend_from_slice(&count.to_le_bytes());
                out.extend_from_slice(data);
            }
            _ => return Err(format!("{} has a value of the wrong type", field.name)),
        }
    }
    Ok(out)
}

fn seal(mut payload: Vec<u8>) -> String {
    let crc = crc32(&payload);
    payload.extend_from_slice(&crc.to_le_bytes());
    grouped(&to_base32(&payload))
}

/// The code for these categories of a preset's values (every field of each must be in `edits`).
pub fn encode(
    cats: &[Category],
    edits: &[(&'static Field, Option<Value>)],
) -> Result<String, String> {
    let code = seal(payload(cats, edits)?);
    if code.len() > MAX_CHARS {
        return Err("This preset is too big for a code.".into());
    }
    Ok(code)
}

// ---------------------------------------------------------------- reading a code

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

const SHORT: &str = "The code ends too early. Copy it again.";

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], String> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|e| *e <= self.buf.len())
            .ok_or(SHORT)?;
        let s = &self.buf[self.pos..end];
        self.pos = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn i32(&mut self) -> Result<i32, String> {
        Ok(self.u32()? as i32)
    }
    fn str(&mut self) -> Result<String, String> {
        let n = usize::from(self.u8()?);
        let b = self.take(n)?;
        if !b.is_ascii() {
            return Err("The code has text that is not plain letters and digits.".into());
        }
        Ok(String::from_utf8_lossy(b).into_owned())
    }
}

fn wrong<T>(e: impl std::fmt::Display) -> Result<T, String> {
    Err(format!(
        "The code holds a value the game would not accept ({e})."
    ))
}

fn shown(v: f64) -> String {
    format!("{}", (v * 1e4).round() / 1e4)
}

fn read_value(
    r: &mut Reader,
    field: &'static Field,
    clamped: &mut Vec<Clamp>,
) -> Result<Value, String> {
    let v = match field.kind {
        Kind::Float(lo, hi) => {
            let f = f32::from_bits(r.u32()?);
            if !f.is_finite() {
                return wrong(format!("{} is not a number", field.name));
            }
            if (lo..=hi).contains(&f) {
                Value::float(f)
            } else {
                let to = f.clamp(lo, hi);
                clamped.push(Clamp {
                    field,
                    from: shown(f64::from(f)),
                    to: shown(f64::from(to)),
                });
                Value::float(to)
            }
        }
        Kind::Int(lo, hi) => {
            let i = r.i32()?;
            if (lo..=hi).contains(&i) {
                Value::Int(i)
            } else {
                let to = i.clamp(lo, hi);
                clamped.push(Clamp {
                    field,
                    from: i.to_string(),
                    to: to.to_string(),
                });
                Value::Int(to)
            }
        }
        Kind::Bool => match r.u8()? {
            0 => Value::Bool(false),
            1 => Value::Bool(true),
            _ => return wrong(format!("{} is not on or off", field.name)),
        },
        Kind::Resolution => Value::Str(r.str()?),
        Kind::Enum(_) => {
            let enum_name = r.str()?;
            let n = r.str()?;
            Value::Byte {
                enum_name,
                value: ByteValue::Name(n),
            }
        }
        Kind::Bindings => {
            let n = usize::from(r.u16()?);
            if n > MAX_BINDINGS {
                return wrong("too many bindings");
            }
            let mut list = Vec::with_capacity(n);
            for _ in 0..n {
                let (action, key, axis_sign, press_type, remappable) =
                    (r.str()?, r.str()?, r.str()?, r.str()?, r.str()?);
                let speed = r.u32()?;
                if !f32::from_bits(speed).is_finite() {
                    return wrong("a binding has a speed that is not a number");
                }
                let required = match r.u8()? {
                    0 => false,
                    1 => true,
                    _ => return wrong("a binding flag is not on or off"),
                };
                list.push(Binding {
                    action,
                    key,
                    axis_sign,
                    press_type,
                    remappable,
                    speed,
                    required,
                });
            }
            settings::encode_bindings(&list).or_else(wrong)?
        }
        Kind::StructArray => {
            let n = usize::from(r.u16()?);
            if !(4..=MAX_ARRAY_BYTES).contains(&n) {
                return wrong("an option list has a bad size");
            }
            let raw = r.take(n)?;
            Value::Array {
                count: i32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]),
                data: raw[4..].to_vec(),
            }
        }
    };
    settings::validate(field, &v).or_else(wrong)?;
    Ok(v)
}

/// Reads a code. Nothing is trusted: see the module notes.
pub fn decode(text: &str) -> Result<Contents, String> {
    if text.len() > MAX_CHARS * 2 {
        return Err(format!(
            "This is too long to be a code (at most {MAX_CHARS} characters)."
        ));
    }
    let text = text.trim();
    let (head, rest) = text
        .split_once('-')
        .ok_or("This does not look like a code. A code starts with RLSM1-.")?;
    if !head.eq_ignore_ascii_case(PREFIX) {
        let h = head.as_bytes();
        let other = h.len() == PREFIX.len()
            && h[..4].eq_ignore_ascii_case(b"RLSM")
            && h[4..].iter().all(u8::is_ascii_digit);
        return Err(if other {
            format!(
                "This code is from another version of the app ({}). This one reads {PREFIX}.",
                head.to_ascii_uppercase()
            )
        } else {
            "This does not look like a code. A code starts with RLSM1-.".into()
        });
    }
    let body: String = rest
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    if body.len() > MAX_CHARS {
        return Err(format!(
            "This is too long to be a code (at most {MAX_CHARS} characters)."
        ));
    }
    let bytes = from_base32(&body)?;
    if bytes.len() < 6 {
        return Err(SHORT.into());
    }
    let (data, tail) = bytes.split_at(bytes.len() - 4);
    if crc32(data).to_le_bytes() != tail {
        return Err(
            "The checksum does not match: the code was mistyped or changed. Copy it again.".into(),
        );
    }

    let mut r = Reader { buf: data, pos: 0 };
    if r.u8()? != FORMAT {
        return Err("This code uses a format this version of the app does not know.".into());
    }
    for (_, expected) in VERSIONS {
        if r.i32()? != expected.unwrap_or(-1) {
            return Err(
                "This code was made for other game file versions. Nothing was read.".into(),
            );
        }
    }
    let mask = r.u8()?;
    if mask == 0 || u32::from(mask) >= 1 << category::ALL.len() {
        return wrong("its list of categories is not valid");
    }
    let categories: Vec<Category> = category::ALL
        .iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, c)| *c)
        .collect();
    let mut edits: Edits = Vec::new();
    let mut clamped = Vec::new();
    for field in settings::FIELDS
        .iter()
        .filter(|f| categories.contains(&Category::of(f)))
    {
        match r.u8()? {
            0 => edits.push((field, None)),
            1 => {
                let v = read_value(&mut r, field, &mut clamped)?;
                edits.push((field, Some(v)));
            }
            _ => return wrong("a setting is neither set nor default"),
        }
    }
    if r.pos != data.len() {
        return Err("The code has extra data after the settings.".into());
    }
    Ok(Contents {
        categories,
        edits,
        clamped,
        chars: body.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::format::build_struct_array;
    use crate::save::settings::FIELDS;

    fn binding(action: &str, key: &str) -> Binding {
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

    /// A made-up but valid value for a field. `n` varies it; every third field stays at default.
    fn sample(field: &'static Field, n: usize) -> Option<Value> {
        if n % 3 == 2 {
            return None;
        }
        Some(match field.kind {
            Kind::Float(lo, hi) => Value::float(lo + (hi - lo) * 0.37),
            Kind::Int(lo, hi) => Value::Int(lo + (hi - lo) / 3),
            Kind::Bool => Value::Bool(n.is_multiple_of(2)),
            Kind::Resolution => Value::Str("1920x1080".into()),
            Kind::Enum(e) => Value::Byte {
                enum_name: e.into(),
                value: ByteValue::Name("Some_Choice".into()),
            },
            Kind::Bindings => {
                settings::encode_bindings(&[binding("Jump", "SpaceBar"), binding("SteerLeft", "Q")])
                    .unwrap()
            }
            Kind::StructArray => build_struct_array(&[]).unwrap(),
        })
    }

    fn edits_for(cats: &[Category]) -> Edits {
        FIELDS
            .iter()
            .filter(|f| cats.contains(&Category::of(f)))
            .enumerate()
            .map(|(i, f)| (f, sample(f, i)))
            .collect()
    }

    fn camera() -> Vec<Category> {
        vec![Category::Camera]
    }

    /// A valid code whose payload we can damage and reseal.
    fn forged(cats: &[Category], damage: impl FnOnce(&mut Vec<u8>)) -> String {
        let mut p = payload(cats, &edits_for(cats)).unwrap();
        damage(&mut p);
        seal(p)
    }

    fn header_len() -> usize {
        1 + 4 * VERSIONS.len() + 1
    }

    #[test]
    fn crc_and_base32_are_standard() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(to_base32(b"foobar"), "CSQPYRK1E8");
        assert_eq!(from_base32("CSQPYRK1E8").unwrap(), b"foobar");
        for n in 0..40 {
            let bytes: Vec<u8> = (0..n).map(|i| (i * 37 + 11) as u8).collect();
            assert_eq!(from_base32(&to_base32(&bytes)).unwrap(), bytes, "{n}");
        }
    }

    #[test]
    fn every_category_round_trips_exactly() {
        for cats in [
            camera(),
            category::ALL.to_vec(),
            vec![Category::Controller, Category::Video],
        ] {
            let edits = edits_for(&cats);
            let code = encode(&cats, &edits).unwrap();
            assert!(code.starts_with("RLSM1-"));
            assert!(code.len() <= MAX_CHARS, "{}", code.len());
            let back = decode(&code).unwrap();
            assert_eq!(back.categories, cats);
            assert!(back.clamped.is_empty());
            assert_eq!(back.edits.len(), edits.len());
            for ((f1, v1), (f2, v2)) in edits.iter().zip(&back.edits) {
                assert!(std::ptr::eq(*f1, *f2));
                assert_eq!(v1, v2, "{}", f1.name);
            }
        }
    }

    #[test]
    fn typing_slips_and_line_breaks_are_forgiven() {
        let code = encode(&camera(), &edits_for(&camera())).unwrap();
        let (head, body) = code.split_once('-').unwrap();
        let messy = format!(
            " {}-\n{}\r\n ",
            head.to_lowercase(),
            body.replace('0', "o")
                .replace('1', "l")
                .replace('-', " ")
                .to_lowercase()
        );
        let values = |c: Contents| c.edits.into_iter().map(|(_, v)| v).collect::<Vec<_>>();
        assert_eq!(
            values(decode(&messy).unwrap()),
            values(decode(&code).unwrap())
        );
    }

    #[test]
    fn the_field_table_is_pinned() {
        // The code layout follows FIELDS. If this fails, a field was added, moved or changed:
        // bump PREFIX and FORMAT, then update the number.
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for f in &FIELDS {
            for b in format!("{}{}{:?}", f.class, f.path(), f.kind).bytes() {
                h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        assert_eq!(h, PINNED, "FIELDS changed: {h:#x}");
    }
    const PINNED: u64 = 0x695b_e651_2848_0e11;

    #[test]
    fn hostile_text_is_refused_with_a_sentence() {
        let good = encode(&camera(), &edits_for(&camera())).unwrap();
        let cases: Vec<(&str, String)> = vec![
            ("empty", String::new()),
            ("spaces", "   ".into()),
            ("no dash", "RLSM1".into()),
            ("only prefix", "RLSM1-".into()),
            ("not a code", "hello world".into()),
            ("other version", good.replacen("RLSM1", "RLSM2", 1)),
            ("other version 99", good.replacen("RLSM1", "RLSM99", 1)),
            ("json", r#"{"format": "x"}"#.into()),
            ("multibyte head", "RLS\u{e9}-0000".into()),
            ("multibyte head 2", "\u{e9}\u{e9}\u{e9}-0000".into()),
            ("bad letter U", good.replacen('-', "-U", 2)),
            ("symbols", format!("{good}!!")),
            ("emoji", format!("{good}\u{1F600}")),
            ("too long", format!("RLSM1-{}", "0".repeat(MAX_CHARS + 1))),
            ("huge", "A".repeat(10_000_000)),
            ("truncated", good[..good.len() - 7].to_string()),
            ("one char short", good[..good.len() - 1].to_string()),
            ("one char extra", format!("{good}0")),
            ("flipped char", {
                let mut c: Vec<char> = good.chars().collect();
                let i = 20;
                c[i] = if c[i] == '2' { '3' } else { '2' };
                c.into_iter().collect()
            }),
        ];
        for (what, code) in cases {
            let e = decode(&code).expect_err(what);
            assert!(e.len() > 15 && e.ends_with(['.', ')']), "{what}: {e}");
        }
    }

    #[test]
    fn a_valid_checksum_does_not_make_a_bad_payload_good() {
        let h = header_len();
        let cases: Vec<(&str, String)> = vec![
            ("wrong format byte", forged(&camera(), |p| p[0] = 2)),
            ("other game versions", forged(&camera(), |p| p[1] ^= 0x55)),
            ("no categories", forged(&camera(), |p| p[h - 1] = 0)),
            (
                "unknown category bit",
                forged(&camera(), |p| p[h - 1] |= 0x80),
            ),
            ("bad present flag", forged(&camera(), |p| p[h] = 2)),
            ("extra data", forged(&camera(), |p| p.push(0))),
            ("cut short", forged(&camera(), |p| p.truncate(p.len() - 3))),
            (
                "nan float",
                forged(&camera(), |p| {
                    p[h] = 1;
                    p[h + 1..h + 5].copy_from_slice(&f32::NAN.to_bits().to_le_bytes());
                }),
            ),
            (
                "infinite float",
                forged(&camera(), |p| {
                    p[h] = 1;
                    p[h + 1..h + 5].copy_from_slice(&f32::INFINITY.to_bits().to_le_bytes());
                }),
            ),
            ("only the header", forged(&camera(), |p| p.truncate(h))),
        ];
        for (what, code) in cases {
            let e = decode(&code).expect_err(what);
            assert!(e.len() > 15, "{what}: {e}");
        }
    }

    #[test]
    fn out_of_range_numbers_are_clamped_and_reported() {
        let h = header_len();
        // The first camera field is a float with a known range.
        let first = FIELDS
            .iter()
            .find(|f| Category::of(f) == Category::Camera)
            .unwrap();
        let Kind::Float(_, hi) = first.kind else {
            panic!("camera starts with a float")
        };
        let code = forged(&camera(), |p| {
            p[h] = 1;
            p[h + 1..h + 5].copy_from_slice(&(hi * 4.0 + 100.0).to_bits().to_le_bytes());
        });
        let c = decode(&code).unwrap();
        assert_eq!(c.clamped.len(), 1);
        assert!(std::ptr::eq(c.clamped[0].field, first));
        assert_eq!(c.edits[0].1, Some(Value::float(hi)));
        assert_eq!(c.clamped[0].to, shown(f64::from(hi)));
    }

    #[test]
    fn bindings_and_text_are_checked_like_preset_files() {
        let cats = vec![Category::KeyboardMouse];
        let h = header_len();
        let field = FIELDS
            .iter()
            .find(|f| {
                Category::of(f) == Category::KeyboardMouse && matches!(f.kind, Kind::Bindings)
            })
            .unwrap();
        // Find where the bindings sit: write a code with only that field present by hand.
        let idx = FIELDS
            .iter()
            .filter(|f| Category::of(f) == Category::KeyboardMouse)
            .position(|f| std::ptr::eq(f, field))
            .unwrap();
        let edits: Edits = FIELDS
            .iter()
            .filter(|f| Category::of(f) == Category::KeyboardMouse)
            .map(|f| {
                (
                    f,
                    if std::ptr::eq(f, field) {
                        Some(settings::encode_bindings(&[binding("Jump", "L")]).unwrap())
                    } else {
                        None
                    },
                )
            })
            .collect();
        let base = payload(&cats, &edits).unwrap();
        let at = h + idx; // every field before it is a one-byte "default"
        assert_eq!(base[at], 1);
        let count_at = at + 1;
        assert_eq!(u16::from_le_bytes([base[count_at], base[count_at + 1]]), 1);

        let with = |f: &dyn Fn(&mut Vec<u8>)| {
            let mut p = base.clone();
            f(&mut p);
            decode(&seal(p))
        };
        assert!(with(&|_| {}).is_ok());
        // Too many bindings.
        assert!(
            with(&|p| p[count_at..count_at + 2].copy_from_slice(&5000u16.to_le_bytes())).is_err()
        );
        // Claims more bindings than there are bytes.
        assert!(with(&|p| p[count_at..count_at + 2].copy_from_slice(&3u16.to_le_bytes())).is_err());
        // A name with a space, a slash, non-ASCII bytes.
        for bad in [b' ', b'/', 0xC3] {
            let r = with(&|p| p[count_at + 2 + 1] = bad); // first byte of the action name
            assert!(r.is_err(), "{bad:#x}");
        }
        // A speed that is not a number.
        let speed_at = base.len() - 4 - 1;
        assert!(
            with(&|p| p[speed_at..speed_at + 4].copy_from_slice(&f32::NAN.to_bits().to_le_bytes()))
                .is_err()
        );
        // A flag that is neither 0 nor 1.
        assert!(
            with(&|p| {
                let n = p.len();
                p[n - 1] = 7;
            })
            .is_err()
        );
    }

    #[test]
    fn a_missing_value_cannot_be_encoded() {
        let mut edits = edits_for(&camera());
        edits.pop();
        assert!(encode(&camera(), &edits).is_err());
        assert!(encode(&[], &edits).is_err());
    }
}
