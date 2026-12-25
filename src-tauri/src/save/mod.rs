//! Reader and writer for the game's profile save files (`.save`).
//!
//! Layers, each in its own module: `crypto` (envelope), `format` (typed tree),
//! `files` (which file to use), `settings` (managed fields), `guard` (fail closed).
//! Everything here is our own code, written from the public facts and our own diffs.

pub mod category;
pub mod crypto;
pub mod diff;
pub mod files;
pub mod format;
pub mod guard;
pub mod preset;
pub mod settings;
pub mod share;
#[cfg(test)]
pub(crate) mod testkit;

use std::fmt;

/// Every failure is a value: hostile or damaged input must never panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// The file is shorter than its header, or its sizes do not add up.
    BadLength(&'static str),
    /// The stored checksum does not match the data.
    BadChecksum,
    /// The input is larger than we are willing to handle.
    TooLarge(usize),
    /// The data ends before a field is complete (position of the field).
    Truncated(usize),
    /// A field has an impossible or non-canonical value (what, position).
    Malformed(&'static str, usize),
    /// The disk refused (message of the OS error).
    Io(String),
    /// A setting that is unknown, out of range, of the wrong type, or whose place in the file is unclear.
    Invalid(String),
    /// The game is running (or we cannot tell): nothing is read or written.
    GameNotClosed,
    /// A format or version we have not mapped. We touch nothing.
    Unsupported(String),
    /// Writing failed; the message says what was restored.
    WriteFailed(String),
    /// No file of the group can be used.
    NoUsableFile,
    /// A property type we have never mapped. We refuse instead of guessing.
    UnknownType(String),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadLength(why) => write!(f, "bad save length: {why}"),
            Self::BadChecksum => write!(f, "save checksum mismatch"),
            Self::TooLarge(n) => write!(f, "save data too large ({n} bytes)"),
            Self::Truncated(at) => write!(f, "save data ends too early at byte {at}"),
            Self::Malformed(what, at) => write!(f, "malformed save: {what} at byte {at}"),
            Self::Io(e) => write!(f, "file error: {e}"),
            Self::Invalid(why) => write!(f, "invalid setting: {why}"),
            Self::GameNotClosed => write!(f, "Rocket League is running or its state is unknown"),
            Self::Unsupported(why) => write!(f, "unsupported save: {why}"),
            Self::WriteFailed(why) => write!(f, "write failed: {why}"),
            Self::NoUsableFile => write!(f, "no usable save file in the group"),
            Self::UnknownType(t) => write!(f, "unknown property type {t:?}"),
        }
    }
}

impl std::error::Error for SaveError {}
