//! Formatting helpers for fixed width hex dumps.
//!
//! Every line carries a zero padded offset, the hex pairs for the chunk and an
//! ASCII gutter where unprintable bytes show up as dots.

use crate::error::HexError;

/// Default number of bytes per line.
pub const DEFAULT_WIDTH: usize = 16;
/// Upper bound for the width flag; keeps lines readable on an 80 column terminal.
pub const MAX_WIDTH: usize = 64;
/// A gap is inserted after every this many hex columns.
const GROUP: usize = 8;

/// Rendering knobs resolved from the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Bytes shown per line.
    pub width: usize,
    /// Optional cap on how many bytes get dumped.
    pub limit: Option<usize>,
}

impl Default for Options {
    fn default() -> Self {
        Options { width: DEFAULT_WIDTH, limit: None }
    }
}

impl Options {
    /// Validate a width and limit pair coming from the CLI.
    pub fn new(width: usize, limit: Option<usize>) -> Result<Self, HexError> {
        if width == 0 || width > MAX_WIDTH {
            return Err(HexError::WidthOutOfRange(width));
        }
        Ok(Options { width, limit })
    }

    /// Slice the input down to the requested number of bytes.
    pub fn take<'a>(&self, bytes: &'a [u8]) -> &'a [u8] {
        match self.limit {
            Some(limit) if limit < bytes.len() => &bytes[..limit],
            _ => bytes,
        }
    }
}

/// Width of the offset column for an input of `total` bytes.
pub fn offset_width(total: usize) -> usize {
    let last = total.saturating_sub(1);
    format!("{:x}", last).len().max(4)
}

/// Render a single offset, zero padded to `width` columns.
pub fn format_offset(offset: usize, width: usize) -> String {
    format!("{:0width$x}", offset, width = width)
}

/// Printable ASCII view of a chunk; everything else becomes a dot.
pub fn ascii_gutter(chunk: &[u8]) -> String {
    chunk
        .iter()
        .map(|&byte| {
            if (0x20..=0x7e).contains(&byte) {
                byte as char
            } else {
                '.'
            }
        })
        .collect()
}

/// Hex column for one chunk, padded so short tails keep the gutter aligned.
pub fn hex_pairs(chunk: &[u8], width: usize) -> String {
    let mut out = String::with_capacity(width * 3);
    for index in 0..width {
        if index > 0 {
            out.push(' ');
            if index % GROUP == 0 {
                out.push(' ');
            }
        }
        match chunk.get(index) {
            Some(byte) => out.push_str(&format!("{:02x}", byte)),
            None => out.push_str("  "),
        }
    }
    out
}

/// Full line: offset, hex column and ASCII gutter.
pub fn format_line(offset: usize, chunk: &[u8], options: &Options, pad: usize) -> String {
    format!(
        "{}  {}  |{}|",
        format_offset(offset, pad),
        hex_pairs(chunk, options.width),
        ascii_gutter(chunk)
    )
}

/// One line per chunk, without a trailing newline.
pub fn dump(bytes: &[u8], options: Options) -> Vec<String> {
    let pad = offset_width(bytes.len());
    bytes
        .chunks(options.width)
        .enumerate()
        .map(|(index, chunk)| format_line(index * options.width, chunk, &options, pad))
        .collect()
}

/// Whole dump as text, newline terminated. Empty input yields an empty string.
pub fn render(bytes: &[u8], options: Options) -> String {
    let limited = options.take(bytes);
    let lines = dump(limited, options);
    if lines.is_empty() {
        return String::new();
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}
