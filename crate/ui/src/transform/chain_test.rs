use super::apply;
use super::transformed::Transformed;
use crate::core_theme::THEME;
use crate::event::{ChildLine, TransformId};
use crate::glyph::GlyphMode;
use crate::serializer::{Ansi, Plain, Serializer as _};
use crate::sgr::ChildStyle;
use crate::styled_line::StyledLine;

fn transformed(byte_list: &[u8], start: ChildStyle) -> Transformed {
	apply(&[TransformId::Default], &ChildLine::new(byte_list), start)
}

fn styled(byte_list: &[u8]) -> StyledLine {
	StyledLine::child(
		transformed(byte_list, ChildStyle::default())
			.into_line()
			.unwrap(),
	)
}

fn default_chain(byte_list: &[u8]) -> String {
	Plain::new(&THEME).line(&styled(byte_list))
}

fn default_chain_ansi(byte_list: &[u8]) -> String {
	Ansi::new(&THEME, GlyphMode::Ascii, true).line(&styled(byte_list))
}

#[test]
fn default_chain_resolves_carriage_return() {
	assert_eq!(default_chain(b"10%\r50%\r100%"), "100%");
	assert_eq!(default_chain(b"done\r"), "done");
	assert_eq!(default_chain(b"done\r\n"), "done");
	assert_eq!(default_chain(b""), "");
	assert_eq!(default_chain(b"100%\r\x1b[0m"), "100%");
	assert_eq!(default_chain(b"100%\r\x1b[?25h"), "100%");
}

#[test]
fn default_chain_strips_csi_and_osc() {
	assert_eq!(
		default_chain(b"\x1b[1;31merror\x1b[0m \x1b]8;;http://x\x07link\x1b]8;;\x07"),
		"error link"
	);
	assert_eq!(default_chain(b"a\x1b]0;title\x1b\\b"), "ab");
	assert_eq!(default_chain(b"a\x1bMb"), "ab");
	assert_eq!(default_chain(b"a\x1b"), "a");
	assert_eq!(default_chain(b"a\x1b[31"), "a");
	assert_eq!(default_chain(b"\x1b(B\x1b[mdone"), "done");
	assert_eq!(default_chain(b"a\x1b("), "a");
}

#[test]
fn dcs_payload_is_dropped() {
	assert_eq!(default_chain(b"a\x1bPq#0;2;0;0;0\x1b\\b"), "ab");
}

#[test]
fn apc_payload_is_dropped() {
	assert_eq!(default_chain(b"a\x1b_Gf=100;AAAA\x1b\\b"), "ab");
}

#[test]
fn c1_csi_is_escaped() {
	assert_eq!(default_chain(b"\xc2\x9b31mred"), "\\x9b31mred");
}

#[test]
fn bidi_in_child_output_is_escaped() {
	assert_eq!(default_chain("a\u{202e}b".as_bytes()), "a\\u{202e}b");
}

#[test]
fn del_is_escaped() {
	assert_eq!(default_chain(b"a\x7fb"), "a\\x7fb");
}

#[test]
fn default_chain_invalid_utf8_lossy() {
	assert_eq!(default_chain(b"a\xffb"), "a\u{fffd}b");
}

#[test]
fn default_chain_drops_unterminated_osc() {
	assert_eq!(default_chain(b"a\x1b]0;title"), "a");
}

#[test]
fn default_chain_keeps_sgr_as_style() {
	let byte_list = b"\x1b[1;31merror\x1b[0m: x";
	assert_eq!(
		default_chain_ansi(byte_list),
		"\x1b[31m\x1b[1merror\x1b[0m: x"
	);
	assert_eq!(default_chain(byte_list), "error: x");
}

#[test]
fn default_chain_segment_starts_in_its_style() {
	let byte_list = b"\x1b[32m10%\r50%\x1b[0m";
	assert_eq!(default_chain_ansi(byte_list), "\x1b[32m50%\x1b[0m");
	assert_eq!(default_chain(byte_list), "50%");
}

#[test]
fn default_chain_drops_non_sgr_sequence() {
	assert_eq!(
		default_chain_ansi(b"\x1b[2K\r\x1b[1A\x1b[36mLayer\x1b[0m done\x1b[K"),
		"\x1b[36mLayer\x1b[0m done"
	);
}

#[test]
fn default_chain_drops_private_sgr_like_sequence() {
	assert_eq!(default_chain_ansi(b"\x1b[>4;2mx\x1b[?1m"), "x");
}

#[test]
fn docker_pull_frame_keeps_text_only() {
	assert_eq!(
		default_chain(b"\x1b[2A\x1b[2K\rabc123: Downloading [==>   ] 1MB/9MB\r\x1b[2B"),
		"abc123: Downloading [==>   ] 1MB/9MB"
	);
}

#[test]
fn backspace_spinner_keeps_final_text() {
	assert_eq!(
		default_chain(b"x\x08spin|\x08/\x08-\x08\\\x08done"),
		"spindone"
	);
}

#[test]
fn backspace_moves_the_cursor_without_erasing() {
	assert_eq!(default_chain(b"ab\x08"), "ab");
	assert_eq!(default_chain(b"ab\x08c"), "ac");
}

#[test]
fn backspace_never_crosses_segment_start() {
	assert_eq!(default_chain(b"\x08ab"), "ab");
	assert_eq!(default_chain(b"old\rb\x08\x08c"), "c");
}

#[test]
fn text_after_backspace_overwrites_across_a_span_boundary() {
	assert_eq!(default_chain(b"abc\x08\x08\x08X"), "Xbc");
	assert_eq!(
		default_chain_ansi(b"\x1b[31mab\x1b[0mcd\x08\x08\x08X"),
		"\x1b[31ma\x1b[0mXcd"
	);
	assert_eq!(default_chain(b"ab\x08\x08wxyz\x08\x08"), "wxyz");
}

#[test]
fn other_c0_control_is_dropped_but_tab() {
	assert_eq!(default_chain(b"a\x07b\x00c\td\x0e"), "abc\td");
}

#[test]
fn erased_frame_leaves_no_line() {
	for byte_list in [
		b"Building 8/8\r\x1b[2K".as_slice(),
		b"Building 8/8\r\x1b[K",
		b"Building 8/8\r\x1b[0K",
		b"Building 8/8\x1b[2K",
		b"Building 8/8\r\x1b[2K   ",
	] {
		assert_eq!(
			transformed(byte_list, ChildStyle::default()).into_line(),
			None
		);
	}
}

#[test]
fn erase_keeps_what_follows_it() {
	assert_eq!(default_chain(b"old\r\x1b[2Knew"), "new");
	assert_eq!(default_chain(b"\r\x1b[2K"), "");
	assert_eq!(default_chain(b"old\r\x1b[1K"), "old");
	assert_eq!(default_chain(b"new\x1b[K"), "new");
}

#[test]
fn erased_line_keeps_its_end_style_through_the_chain() {
	let erased = apply(
		&[TransformId::Default, TransformId::Default],
		&ChildLine::new(b"\x1b[31mBuilding\r\x1b[2K"),
		ChildStyle::default(),
	);
	let next = transformed(b"still", erased.end());
	assert_eq!(erased.into_line(), None);
	assert_eq!(
		Ansi::new(&THEME, GlyphMode::Ascii, true)
			.line(&StyledLine::child(next.into_line().unwrap())),
		"\x1b[31mstill\x1b[0m"
	);
}

#[test]
fn default_chain_reports_end_style() {
	let previous = transformed(b"\x1b[31mred", ChildStyle::default());
	let next = transformed(b"still", previous.end());
	assert_eq!(
		Ansi::new(&THEME, GlyphMode::Ascii, true)
			.line(&StyledLine::child(next.into_line().unwrap())),
		"\x1b[31mstill\x1b[0m"
	);
}

#[test]
fn empty_chain_keeps_text() {
	let line = apply(&[], &ChildLine::new("x\r\x1b[1my"), ChildStyle::default())
		.into_line()
		.unwrap();
	assert_eq!(
		Plain::new(&THEME).line(&StyledLine::child(line)),
		"x\r\x1b[1my"
	);
}
