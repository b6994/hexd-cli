//! Error type shared by the CLI and the formatting helpers.

use std::error::Error;
use std::fmt;
use std::io;

/// Everything that can go wrong before or while a dump is printed.
#[derive(Debug)]
pub enum HexError {
    /// No positional argument was supplied.
    MissingPath,
    /// A second positional argument appeared.
    TooManyInputs(String),
    /// A flag outside the supported set was seen.
    UnknownFlag(String),
    /// A flag was not followed by a value.
    MissingValue(&'static str),
    /// A numeric flag value could not be parsed.
    InvalidNumber { flag: &'static str, raw: String },
    /// The width fell outside the supported range.
    WidthOutOfRange(usize),
    /// The input file could not be opened or read.
    Open { path: String, source: io::Error },
    /// Writing to standard output failed.
    Read(io::Error),
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexError::MissingPath => {
                write!(f, "no input file given; try: hexd payload.bin --width 16")
            }
            HexError::TooManyInputs(arg) => {
                write!(f, "expected one input file, got an extra argument {arg:?}")
            }
            HexError::UnknownFlag(flag) => {
                write!(f, "unknown flag {flag}; supported flags are --width and --limit")
            }
            HexError::MissingValue(flag) => write!(f, "{flag} needs a value"),
            HexError::InvalidNumber { flag, raw } => {
                write!(f, "{flag} expects a number, got {raw:?}")
            }
            HexError::WidthOutOfRange(width) => {
                write!(f, "width {width} is outside 1..=64")
            }
            HexError::Open { path, source } => write!(f, "cannot open {path}: {source}"),
            HexError::Read(source) => write!(f, "cannot write output: {source}"),
        }
    }
}

impl Error for HexError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            HexError::Open { source, .. } => Some(source),
            HexError::Read(source) => Some(source),
            _ => None,
        }
    }
}

impl From<io::Error> for HexError {
    fn from(source: io::Error) -> Self {
        HexError::Read(source)
    }
}
