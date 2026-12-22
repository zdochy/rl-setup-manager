//! Reader and writer for the game's profile save files (`.save`).
//!
//! Layers, each in its own module: `crypto` (envelope), `format` (typed tree),
//! `files` (which file to use), `settings` (managed fields), `guard` (fail closed).
//! Everything here is our own code, written from the public facts and our own diffs.

pub mod crypto;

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
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadLength(why) => write!(f, "bad save length: {why}"),
            Self::BadChecksum => write!(f, "save checksum mismatch"),
            Self::TooLarge(n) => write!(f, "save data too large ({n} bytes)"),
        }
    }
}

impl std::error::Error for SaveError {}
