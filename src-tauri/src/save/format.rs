//! The decrypted save data as a typed tree, and back to bytes.
//!
//! Layout (all integers little-endian):
//! ```text
//! u32 F005BA11, u32 7FFFFFFF      magic
//! i32 x3                          header values (kept as they are)
//! u32 block length                counts itself; the block starts here
//! block                           per object: u32 FFFFFFFF, then a property list
//! i32 n, n x (str class, u32 position, u32 index)   one entry per object but the first
//! zero padding up to a multiple of 16
//! ```
//! A property list is repeated `str name, str type, i32 size, i32 index, value` and ends with
//! the name `None`. A string is `i32 length` (with its zero terminator) and Latin-1 bytes, or a
//! negative length and UTF-16 for text that needs it.
//!
//! The parser is strict on purpose: sizes must match, strings must be in their canonical form,
//! the type table must match the objects. So whatever parses serializes back to the same bytes,
//! and anything we do not understand is an error, never a guess.

use super::SaveError;

const MAGIC: [u32; 2] = [0xF005_BA11, 0x7FFF_FFFF];
const OBJECT_MARKER: u32 = 0xFFFF_FFFF;
const NONE: &str = "None";
/// Where the block length field sits, and where objects start (4 bytes later).
const LEN_AT: usize = 20;
const BLOCK_START: usize = 24;
const MAX_STRING: usize = 1 << 20;
const MAX_DEPTH: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveTree {
    /// The three `i32` after the magic (we never interpret them).
    pub header: [i32; 3],
    /// The first object is the root (no class); the others carry their class name.
    pub objects: Vec<Object>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub class: Option<String>,
    pub props: Vec<Prop>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prop {
    pub name: String,
    /// Index inside a fixed-size array property; 0 for plain properties.
    pub index: i32,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Stored as a single byte; only 0 and 1 are accepted.
    Bool(bool),
    Int(i32),
    /// Raw bits, so every value (even NaN) round-trips exactly. See [`Value::float`].
    Float(u32),
    Object(i32),
    QWord(u64),
    Str(String),
    Name(String),
    Byte {
        enum_name: String,
        value: ByteValue,
    },
    /// A struct whose body is itself a property list.
    Struct {
        type_name: String,
        props: Vec<Prop>,
    },
    /// The elements are kept as raw bytes: their layout is not self-describing.
    /// `count` is the stored element count; `data` is everything after it.
    Array {
        count: i32,
        data: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ByteValue {
    /// Enum name is `None`: a plain byte.
    Raw(u8),
    /// A named enum value.
    Name(String),
}

impl Value {
    pub fn float(v: f32) -> Self {
        Self::Float(v.to_bits())
    }

    pub fn as_f32(&self) -> Option<f32> {
        match self {
            Self::Float(bits) => Some(f32::from_bits(*bits)),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------- reading

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8], pos: usize) -> Self {
        Self { buf, pos }
    }

    fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], SaveError> {
        if n > self.remaining() {
            return Err(SaveError::Truncated(self.pos));
        }
        let out = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(out)
    }

    fn u32(&mut self) -> Result<u32, SaveError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn i32(&mut self) -> Result<i32, SaveError> {
        Ok(self.u32()? as i32)
    }

    fn u64(&mut self) -> Result<u64, SaveError> {
        let b = self.take(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn string(&mut self) -> Result<String, SaveError> {
        let start = self.pos;
        let n = i64::from(self.i32()?);
        let text = if n == 0 {
            String::new()
        } else if n > 0 {
            let n = n as usize;
            if n > MAX_STRING {
                return Err(SaveError::Malformed("string too long", start));
            }
            let raw = self.take(n)?;
            let (last, text) = raw.split_last().ok_or(SaveError::Truncated(start))?;
            if *last != 0 {
                return Err(SaveError::Malformed("string has no terminator", start));
            }
            text.iter().map(|&b| char::from(b)).collect()
        } else {
            let chars = (-n) as usize;
            if chars > MAX_STRING {
                return Err(SaveError::Malformed("string too long", start));
            }
            let raw = self.take(chars * 2)?;
            let units: Vec<u16> = raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect();
            let (last, text) = units.split_last().ok_or(SaveError::Truncated(start))?;
            if *last != 0 {
                return Err(SaveError::Malformed("string has no terminator", start));
            }
            String::from_utf16(text).map_err(|_| SaveError::Malformed("bad UTF-16", start))?
        };
        // Only the canonical encoding is accepted, so writing gives the same bytes back.
        if encode_string(&text) != self.buf[start..self.pos] {
            return Err(SaveError::Malformed("non-canonical string", start));
        }
        Ok(text)
    }
}

fn read_props(r: &mut Reader, depth: usize) -> Result<Vec<Prop>, SaveError> {
    if depth > MAX_DEPTH {
        return Err(SaveError::Malformed("structs nested too deep", r.pos));
    }
    let mut props = Vec::new();
    loop {
        let name = r.string()?;
        if name == NONE {
            return Ok(props);
        }
        props.push(read_prop(r, name, depth)?);
    }
}

fn read_prop(r: &mut Reader, name: String, depth: usize) -> Result<Prop, SaveError> {
    let at = r.pos;
    let type_name = r.string()?;
    let size = r.i32()?;
    let index = r.i32()?;
    let size = usize::try_from(size).map_err(|_| SaveError::Malformed("negative size", at))?;
    let expect = |ok: bool| {
        if ok {
            Ok(())
        } else {
            Err(SaveError::Malformed("size does not match the type", at))
        }
    };
    let value = match type_name.as_str() {
        "BoolProperty" => {
            expect(size == 0)?;
            match r.take(1)?[0] {
                0 => Value::Bool(false),
                1 => Value::Bool(true),
                _ => return Err(SaveError::Malformed("bool is not 0 or 1", at)),
            }
        }
        "IntProperty" => {
            expect(size == 4)?;
            Value::Int(r.i32()?)
        }
        "ObjectProperty" => {
            expect(size == 4)?;
            Value::Object(r.i32()?)
        }
        "FloatProperty" => {
            expect(size == 4)?;
            Value::Float(r.u32()?)
        }
        "QWordProperty" => {
            expect(size == 8)?;
            Value::QWord(r.u64()?)
        }
        "StrProperty" | "NameProperty" => {
            let start = r.pos;
            let text = r.string()?;
            expect(r.pos - start == size)?;
            if type_name == "StrProperty" {
                Value::Str(text)
            } else {
                Value::Name(text)
            }
        }
        "ByteProperty" => {
            let enum_name = r.string()?;
            let start = r.pos;
            let value = if enum_name == NONE {
                ByteValue::Raw(r.take(1)?[0])
            } else {
                ByteValue::Name(r.string()?)
            };
            expect(r.pos - start == size)?;
            Value::Byte { enum_name, value }
        }
        "StructProperty" => {
            let struct_type = r.string()?;
            let body = r.take(size)?;
            let mut sub = Reader::new(body, 0);
            let props = read_props(&mut sub, depth + 1)?;
            if sub.remaining() != 0 {
                return Err(SaveError::Malformed(
                    "struct size does not match its content",
                    at,
                ));
            }
            Value::Struct {
                type_name: struct_type,
                props,
            }
        }
        "ArrayProperty" => {
            if size < 4 {
                return Err(SaveError::Malformed("array too small for its count", at));
            }
            let body = r.take(size)?;
            let count = i32::from_le_bytes([body[0], body[1], body[2], body[3]]);
            let data = &body[4..];
            // An element is at least one byte, so a larger count cannot be real.
            let count_ok = usize::try_from(count).is_ok_and(|c| c <= data.len());
            if !count_ok {
                return Err(SaveError::Malformed(
                    "array count does not fit its data",
                    at,
                ));
            }
            Value::Array {
                count,
                data: data.to_vec(),
            }
        }
        other => return Err(SaveError::UnknownType(other.to_string())),
    };
    Ok(Prop { name, index, value })
}

/// Parses the decrypted data (the output of `crypto::unseal`).
pub fn parse(plain: &[u8]) -> Result<SaveTree, SaveError> {
    let mut r = Reader::new(plain, 0);
    if [r.u32()?, r.u32()?] != MAGIC {
        return Err(SaveError::Malformed("wrong magic", 0));
    }
    let header = [r.i32()?, r.i32()?, r.i32()?];
    let block_len = r.u32()? as usize;
    if block_len < 4 || block_len > plain.len() - LEN_AT {
        return Err(SaveError::Malformed("block length out of range", LEN_AT));
    }
    let end = LEN_AT + block_len;

    // The block is read through its own reader, so nothing can run past its end.
    let mut block = Reader::new(&plain[..end], BLOCK_START);
    let mut objects = Vec::new();
    let mut marks = Vec::new();
    while block.remaining() > 0 {
        let at = block.pos;
        if block.u32()? != OBJECT_MARKER {
            return Err(SaveError::Malformed("object marker missing", at));
        }
        marks.push(at - BLOCK_START);
        let props = read_props(&mut block, 0)?;
        objects.push(Object { class: None, props });
    }
    if objects.is_empty() {
        return Err(SaveError::Malformed("no objects", BLOCK_START));
    }

    let mut tail = Reader::new(plain, end);
    let count = tail.i32()?;
    let count =
        usize::try_from(count).map_err(|_| SaveError::Malformed("negative type count", end))?;
    if count != objects.len() - 1 {
        return Err(SaveError::Malformed(
            "type table does not match the objects",
            end,
        ));
    }
    for i in 0..count {
        let at = tail.pos;
        let class = tail.string()?;
        let position = tail.u32()? as usize;
        let index = tail.u32()? as usize;
        if position != marks[i + 1] + 4 || index != i {
            return Err(SaveError::Malformed("type table entry does not match", at));
        }
        objects[i + 1].class = Some(class);
    }
    let pad = tail.remaining();
    if pad >= 16
        || plain[tail.pos..].iter().any(|&b| b != 0)
        || !(tail.pos + pad).is_multiple_of(16)
    {
        return Err(SaveError::Malformed("bad padding", tail.pos));
    }
    Ok(SaveTree { header, objects })
}

// ---------------------------------------------------------------- writing

fn encode_string(s: &str) -> Vec<u8> {
    if s.is_empty() {
        return 0i32.to_le_bytes().to_vec();
    }
    let mut out = Vec::new();
    if s.chars().all(|c| u32::from(c) <= 0xFF) {
        let bytes: Vec<u8> = s.chars().map(|c| u32::from(c) as u8).collect();
        out.extend_from_slice(&(bytes.len() as i32 + 1).to_le_bytes());
        out.extend_from_slice(&bytes);
        out.push(0);
    } else {
        let units: Vec<u16> = s.encode_utf16().collect();
        out.extend_from_slice(&(-(units.len() as i32 + 1)).to_le_bytes());
        for u in units {
            out.extend_from_slice(&u.to_le_bytes());
        }
        out.extend_from_slice(&[0, 0]);
    }
    out
}

fn write_props(out: &mut Vec<u8>, props: &[Prop]) -> Result<(), SaveError> {
    for p in props {
        write_prop(out, p)?;
    }
    out.extend_from_slice(&encode_string(NONE));
    Ok(())
}

fn write_prop(out: &mut Vec<u8>, p: &Prop) -> Result<(), SaveError> {
    // Value bytes go first into a buffer, so the size field is always the real size.
    let mut body = Vec::new();
    let mut after_header = Vec::new(); // struct or enum name: written, but not counted in the size
    let type_name = match &p.value {
        Value::Bool(b) => {
            body.push(u8::from(*b));
            "BoolProperty"
        }
        Value::Int(v) => {
            body.extend_from_slice(&v.to_le_bytes());
            "IntProperty"
        }
        Value::Object(v) => {
            body.extend_from_slice(&v.to_le_bytes());
            "ObjectProperty"
        }
        Value::Float(bits) => {
            body.extend_from_slice(&bits.to_le_bytes());
            "FloatProperty"
        }
        Value::QWord(v) => {
            body.extend_from_slice(&v.to_le_bytes());
            "QWordProperty"
        }
        Value::Str(s) => {
            body = encode_string(s);
            "StrProperty"
        }
        Value::Name(s) => {
            body = encode_string(s);
            "NameProperty"
        }
        Value::Byte { enum_name, value } => {
            after_header = encode_string(enum_name);
            match value {
                ByteValue::Raw(b) => body.push(*b),
                ByteValue::Name(s) => body = encode_string(s),
            }
            "ByteProperty"
        }
        Value::Struct { type_name, props } => {
            after_header = encode_string(type_name);
            write_props(&mut body, props)?;
            "StructProperty"
        }
        Value::Array { count, data } => {
            body.extend_from_slice(&count.to_le_bytes());
            body.extend_from_slice(data);
            "ArrayProperty"
        }
    };
    let size = if matches!(p.value, Value::Bool(_)) {
        0
    } else {
        body.len()
    };
    let size = i32::try_from(size).map_err(|_| SaveError::TooLarge(size))?;
    out.extend_from_slice(&encode_string(&p.name));
    out.extend_from_slice(&encode_string(type_name));
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&p.index.to_le_bytes());
    out.extend_from_slice(&after_header);
    out.extend_from_slice(&body);
    Ok(())
}

/// Reads the elements of an array of structs (each one a property list), strictly:
/// the count must be right and every byte must belong to an element.
pub fn parse_struct_array(count: i32, data: &[u8]) -> Result<Vec<Vec<Prop>>, SaveError> {
    // The smallest element is an empty property list: the string "None" (9 bytes).
    let count = usize::try_from(count)
        .ok()
        .filter(|c| *c <= data.len() / 9)
        .ok_or(SaveError::Malformed("array count does not fit its data", 0))?;
    let mut r = Reader::new(data, 0);
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        items.push(read_props(&mut r, 1)?);
    }
    if r.remaining() != 0 {
        return Err(SaveError::Malformed(
            "bytes left after the last array element",
            r.pos,
        ));
    }
    Ok(items)
}

/// The array value holding these struct elements.
pub fn build_struct_array(items: &[Vec<Prop>]) -> Result<Value, SaveError> {
    let mut data = Vec::new();
    for item in items {
        write_props(&mut data, item)?;
    }
    let count = i32::try_from(items.len()).map_err(|_| SaveError::TooLarge(items.len()))?;
    Ok(Value::Array { count, data })
}

/// Serializes a tree to the decrypted data, ready for `crypto::seal`.
pub fn serialize(tree: &SaveTree) -> Result<Vec<u8>, SaveError> {
    let Some(first) = tree.objects.first() else {
        return Err(SaveError::Malformed("no objects", 0));
    };
    if first.class.is_some() || tree.objects[1..].iter().any(|o| o.class.is_none()) {
        return Err(SaveError::Malformed(
            "only the first object has no class",
            0,
        ));
    }
    let mut block = Vec::new();
    let mut table = Vec::new();
    for (i, obj) in tree.objects.iter().enumerate() {
        let mark = block.len();
        block.extend_from_slice(&OBJECT_MARKER.to_le_bytes());
        write_props(&mut block, &obj.props)?;
        if let Some(class) = &obj.class {
            table.extend_from_slice(&encode_string(class));
            table.extend_from_slice(&((mark + 4) as u32).to_le_bytes());
            table.extend_from_slice(&((i - 1) as u32).to_le_bytes());
        }
    }
    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC[0].to_le_bytes());
    out.extend_from_slice(&MAGIC[1].to_le_bytes());
    for h in tree.header {
        out.extend_from_slice(&h.to_le_bytes());
    }
    out.extend_from_slice(&((block.len() + 4) as u32).to_le_bytes());
    out.extend_from_slice(&block);
    out.extend_from_slice(&((tree.objects.len() - 1) as i32).to_le_bytes());
    out.extend_from_slice(&table);
    out.resize(out.len().next_multiple_of(16), 0);
    Ok(out)
}

/// Synthetic data built by our own code. No real save is ever used as a fixture.
#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;

    pub fn prop(name: &str, value: Value) -> Prop {
        Prop {
            name: name.to_string(),
            index: 0,
            value,
        }
    }

    pub fn object(class: Option<&str>, props: Vec<Prop>) -> Object {
        Object {
            class: class.map(str::to_string),
            props,
        }
    }

    /// One element of a struct array, as the game stores bindings.
    pub fn binding_element(action: &str, key: &str) -> Vec<u8> {
        let mut out = Vec::new();
        write_props(
            &mut out,
            &[
                prop("Action", Value::Name(action.to_string())),
                prop("Key", Value::Name(key.to_string())),
                prop("Speed", Value::float(0.0)),
                prop("bRequired", Value::Bool(false)),
            ],
        )
        .unwrap();
        out
    }

    pub fn bindings(pairs: &[(&str, &str)]) -> Value {
        let data: Vec<u8> = pairs
            .iter()
            .flat_map(|(a, k)| binding_element(a, k))
            .collect();
        Value::Array {
            count: pairs.len() as i32,
            data,
        }
    }

    /// A tree that uses every property type, nested structs, UTF-16 text and a repeated class.
    pub fn sample_tree() -> SaveTree {
        let camera = Value::Struct {
            type_name: "ProfileCameraSettings".into(),
            props: vec![
                prop("FOV", Value::float(110.0)),
                prop("Distance", Value::float(270.0)),
                prop("bFreeLookSmoothing", Value::Bool(false)),
                prop(
                    "Inner",
                    Value::Struct {
                        type_name: "Deep".into(),
                        props: vec![prop("N", Value::Int(-5))],
                    },
                ),
            ],
        };
        SaveTree {
            header: [868, 34, 0],
            objects: vec![
                object(
                    None,
                    vec![
                        prop("SaveTick", Value::Int(40157)),
                        prop("SaveTimestamp", Value::Int(1_797_968_126)),
                        prop("Stamp", Value::QWord(u64::MAX - 3)),
                        prop("Ref", Value::Object(-1)),
                        prop("Label", Value::Str("plain text".into())),
                        prop("Wide", Value::Str("caf\u{e9} \u{4e16}\u{754c}".into())),
                        prop("Empty", Value::Str(String::new())),
                        Prop {
                            name: "Slot".into(),
                            index: 2,
                            value: Value::Int(7),
                        },
                    ],
                ),
                object(
                    Some("TAGame.ProfileCameraSave_TA"),
                    vec![
                        prop("Camera", camera),
                        prop(
                            "Preset",
                            Value::Byte {
                                enum_name: "ECameraSettingsPreset".into(),
                                value: ByteValue::Name("CameraSettingsPreset_Custom".into()),
                            },
                        ),
                        prop(
                            "Level",
                            Value::Byte {
                                enum_name: "None".into(),
                                value: ByteValue::Raw(3),
                            },
                        ),
                        prop("Nan", Value::Float(0x7FC0_0001)),
                    ],
                ),
                object(
                    Some("TAGame.ProfilePCSave_TA"),
                    vec![
                        prop(
                            "PCBindings",
                            bindings(&[("Jump", "SpaceBar"), ("Boost", "LeftShift")]),
                        ),
                        prop("Version", Value::Int(2)),
                    ],
                ),
                object(Some("TAGame.ProfilePCSave_TA"), vec![]),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;
    use crate::save::crypto;

    #[test]
    fn sample_roundtrips_exactly() {
        let tree = sample_tree();
        let bytes = serialize(&tree).unwrap();
        assert_eq!(bytes.len() % 16, 0);
        let back = parse(&bytes).unwrap();
        assert_eq!(back, tree);
        assert_eq!(serialize(&back).unwrap(), bytes);
        // Through the envelope too.
        let file = crypto::seal(&bytes).unwrap();
        assert_eq!(crypto::unseal(&file).unwrap(), bytes);
    }

    #[test]
    fn floats_keep_their_bits() {
        let tree = parse(&serialize(&sample_tree()).unwrap()).unwrap();
        let Value::Float(bits) = tree.objects[1].props[3].value else {
            panic!("not a float")
        };
        assert_eq!(bits, 0x7FC0_0001);
        assert_eq!(Value::float(0.35).as_f32(), Some(0.35));
    }

    #[test]
    fn every_truncation_is_a_clean_error() {
        let bytes = serialize(&sample_tree()).unwrap();
        for cut in 0..bytes.len() {
            assert!(
                parse(&bytes[..cut]).is_err(),
                "prefix of {cut} bytes parsed"
            );
        }
    }

    fn patch(bytes: &[u8], at: usize, with: &[u8]) -> Vec<u8> {
        let mut v = bytes.to_vec();
        v[at..at + with.len()].copy_from_slice(with);
        v
    }

    fn find(bytes: &[u8], needle: &[u8]) -> usize {
        bytes
            .windows(needle.len())
            .position(|w| w == needle)
            .unwrap()
    }

    #[test]
    fn header_and_table_damage_is_rejected() {
        let good = serialize(&sample_tree()).unwrap();
        assert!(parse(&patch(&good, 0, &[0; 4])).is_err(), "magic");
        assert!(
            parse(&patch(&good, LEN_AT, &u32::MAX.to_le_bytes())).is_err(),
            "huge block"
        );
        assert!(
            parse(&patch(&good, LEN_AT, &0u32.to_le_bytes())).is_err(),
            "zero block"
        );
        // Type table: wrong count, wrong position, wrong index.
        let class = find(&good, b"TAGame.ProfileCameraSave_TA\0");
        let table_start = class - 4 - 4; // before the length of the first class name: count
        assert!(
            parse(&patch(&good, table_start, &9i32.to_le_bytes())).is_err(),
            "count"
        );
        let pos_at = class + b"TAGame.ProfileCameraSave_TA\0".len();
        assert!(
            parse(&patch(&good, pos_at, &1u32.to_le_bytes())).is_err(),
            "position"
        );
        assert!(
            parse(&patch(&good, pos_at + 4, &5u32.to_le_bytes())).is_err(),
            "index"
        );
        // Padding must be zero.
        let mut padded = good.clone();
        if let Some(last) = padded.last_mut().filter(|b| **b == 0 && good.len() > 16) {
            *last = 1;
            assert!(parse(&padded).is_err(), "padding");
        }
    }

    #[test]
    fn bad_strings_are_rejected() {
        let good = serialize(&sample_tree()).unwrap();
        let at = find(&good, b"SaveTick") - 4;
        // Length too long for the data, negative huge, i32::MIN, lying about the terminator.
        for bad in [0x7FFF_FFF0i32, -0x7FFF_FFF0, i32::MIN, 3, -1] {
            assert!(
                parse(&patch(&good, at, &bad.to_le_bytes())).is_err(),
                "length {bad}"
            );
        }
        // Terminator replaced by a letter.
        let end = at + 4 + "SaveTick".len();
        assert!(parse(&patch(&good, end, b"X")).is_err());
        // Non-canonical: UTF-16 for text that fits in 8 bits.
        let mut wide = Vec::new();
        wide.extend_from_slice(&(-2i32).to_le_bytes());
        wide.extend_from_slice(&[b'A', 0, 0, 0]);
        let mut r = Reader::new(&wide, 0);
        assert!(r.string().is_err());
        // Lone surrogate.
        let mut lone = Vec::new();
        lone.extend_from_slice(&(-2i32).to_le_bytes());
        lone.extend_from_slice(&[0x00, 0xD8, 0, 0]);
        assert!(Reader::new(&lone, 0).string().is_err());
    }

    #[test]
    fn bad_property_fields_are_rejected() {
        let good = serialize(&sample_tree()).unwrap();
        // Unknown property type.
        let at = find(&good, b"IntProperty");
        let unknown = patch(&good, at, b"XntProperty");
        assert_eq!(
            parse(&unknown),
            Err(SaveError::UnknownType("XntProperty".into()))
        );
        // Wrong size for an int, negative size, size past the end.
        let size_at = find(&good, b"IntProperty\0") + b"IntProperty\0".len();
        for bad in [8i32, -4, 0x7FFF_FFF0] {
            assert!(
                parse(&patch(&good, size_at, &bad.to_le_bytes())).is_err(),
                "size {bad}"
            );
        }
        // A bool that is neither 0 nor 1.
        let b_at = find(&good, b"bFreeLookSmoothing\0");
        let value_at = b_at + b"bFreeLookSmoothing\0".len() + 4 + b"BoolProperty\0".len() + 8;
        assert!(parse(&patch(&good, value_at, &[2])).is_err());
    }

    #[test]
    fn huge_array_counts_are_rejected_without_allocating() {
        let good = serialize(&sample_tree()).unwrap();
        let at = find(&good, b"ArrayProperty\0") + b"ArrayProperty\0".len() + 8;
        for bad in [i32::MAX, -1, 1 << 24] {
            assert!(
                parse(&patch(&good, at, &bad.to_le_bytes())).is_err(),
                "count {bad}"
            );
        }
        // A struct claiming a size far beyond the data.
        let s = find(&good, b"StructProperty\0") + b"StructProperty\0".len();
        assert!(parse(&patch(&good, s, &0x7FFF_FFF0i32.to_le_bytes())).is_err());
    }

    #[test]
    fn deep_nesting_is_refused() {
        let mut tree = sample_tree();
        let mut inner = vec![prop("x", Value::Int(1))];
        for _ in 0..40 {
            inner = vec![prop(
                "s",
                Value::Struct {
                    type_name: "S".into(),
                    props: inner,
                },
            )];
        }
        tree.objects[0].props = inner;
        assert!(parse(&serialize(&tree).unwrap()).is_err());
    }

    #[test]
    fn serialize_refuses_a_bad_tree() {
        let mut tree = sample_tree();
        tree.objects[1].class = None;
        assert!(serialize(&tree).is_err());
        assert!(
            serialize(&SaveTree {
                header: [0; 3],
                objects: vec![]
            })
            .is_err()
        );
    }

    struct Xorshift(u64);
    impl Xorshift {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    #[test]
    fn random_bytes_never_panic() {
        let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
        for _ in 0..3000 {
            let len = (rng.next() % 400) as usize;
            let buf: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
            let _ = parse(&buf);
        }
    }

    #[test]
    fn mutated_files_never_panic_and_stay_exact() {
        let good = serialize(&sample_tree()).unwrap();
        let mut rng = Xorshift(0xDEAD_BEEF_CAFE_F00D);
        let mut accepted = 0;
        for _ in 0..20_000 {
            let mut v = good.clone();
            for _ in 0..=(rng.next() % 3) {
                let at = (rng.next() as usize) % v.len();
                v[at] = rng.next() as u8;
            }
            if let Ok(tree) = parse(&v) {
                // Whatever is accepted must serialize back to the very same bytes.
                assert_eq!(serialize(&tree).unwrap(), v);
                accepted += 1;
            }
        }
        assert!(
            accepted > 0,
            "mutations should sometimes leave valid files (value changes)"
        );
    }

    /// Reads a real save COPY (outside the repo) given by `RL_TEST_SAVE`; skipped otherwise.
    #[test]
    fn real_save_copy_roundtrips_byte_for_byte() {
        let Ok(path) = std::env::var("RL_TEST_SAVE") else {
            return;
        };
        let file = std::fs::read(&path).expect("read test copy");
        let plain = crypto::unseal(&file).unwrap();
        let tree = parse(&plain).expect("real save must parse");
        assert!(tree.objects.len() > 100);
        assert_eq!(
            serialize(&tree).unwrap(),
            plain,
            "decrypted data differs after round-trip"
        );
        assert_eq!(
            crypto::seal(&serialize(&tree).unwrap()).unwrap(),
            file,
            "file bytes differ"
        );
    }
}
