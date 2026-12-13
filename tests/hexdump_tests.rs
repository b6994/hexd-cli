use hexd::error::HexError;
use hexd::hexdump::{
    ascii_gutter, dump, format_line, format_offset, hex_pairs, offset_width, render, Options,
};

fn opts(width: usize) -> Options {
    Options::new(width, None).expect("width within range")
}

#[test]
fn ascii_gutter_keeps_printable_bytes() {
    assert_eq!(ascii_gutter(b"payload"), "payload");
}

#[test]
fn ascii_gutter_replaces_control_bytes() {
    assert_eq!(ascii_gutter(&[0x00, 0x09, 0x7f, 0xff]), "....");
}

#[test]
fn hex_pairs_pads_the_tail() {
    let column = hex_pairs(&[0xde, 0xad], 4);
    assert!(column.starts_with("de ad"));
    assert_eq!(column.len(), 11);
}

#[test]
fn hex_pairs_groups_every_eight_bytes() {
    let column = hex_pairs(&[0u8; 16], 16);
    assert_eq!(column, "00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00");
}

#[test]
fn offsets_grow_with_the_input_size() {
    assert_eq!(offset_width(0), 4);
    assert_eq!(offset_width(256), 4);
    assert_eq!(offset_width(0x1_0001), 5);
    assert_eq!(format_offset(0x1f, 4), "001f");
}

#[test]
fn dump_splits_input_into_chunks() {
    let bytes: Vec<u8> = (0u8..20).collect();
    let lines = dump(&bytes, opts(8));
    assert_eq!(lines.len(), 3);
    assert!(lines[0].starts_with("0000  "));
    assert!(lines[1].starts_with("0008  "));
    assert!(lines[2].starts_with("0010  "));
}

#[test]
fn line_shows_offset_hex_and_gutter() {
    let options = opts(16);
    let line = format_line(0, b"hello", &options, 4);
    assert!(line.starts_with("0000  68 65 6c 6c 6f"));
    assert!(line.ends_with("|hello|"));
}

#[test]
fn empty_input_renders_nothing() {
    assert_eq!(render(&[], opts(16)), "");
}

#[test]
fn render_honours_the_limit() {
    let options = Options::new(4, Some(3)).expect("valid options");
    let text = render(b"webhook", options);
    assert_eq!(text.lines().count(), 1);
    assert!(text.contains("|web|"));
    assert!(text.ends_with('\n'));
}

#[test]
fn limit_larger_than_input_keeps_everything() {
    let options = Options::new(16, Some(4096)).expect("valid options");
    assert_eq!(options.take(b"abc"), b"abc");
}

#[test]
fn zero_width_is_rejected() {
    let error = Options::new(0, None).unwrap_err();
    assert!(matches!(error, HexError::WidthOutOfRange(0)));
    assert!(error.to_string().contains("1..=64"));
}

#[test]
fn missing_path_message_mentions_the_binary() {
    assert!(HexError::MissingPath.to_string().contains("hexd"));
}
