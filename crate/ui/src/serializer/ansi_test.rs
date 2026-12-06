use crate::sgr::ChildStyle;
use crate::test_support::demo_leaf::{DemoLeaf, DemoSecret, DemoState};
use crate::test_support::demo_theme::DEMO_BASE;
use crate::transform;
use crate::{
	Ansi, ChildLine, GlyphMode, Joint, Piece, Serializer as _, StyledLine, Tone, TransformId,
};

fn ansi(glyph: GlyphMode, color: bool) -> Ansi {
	Ansi::new(&DEMO_BASE, glyph, color)
}

#[test]
fn ansi_uses_console_byte() {
	let line = StyledLine {
		piece_list: vec![Piece::Fragment(DemoState::Ok.into())],
		tone: Tone::Normal,
	};
	assert!(
		ansi(GlyphMode::Ascii, true)
			.line(&line)
			.starts_with("\x1b[32m\x1b[1m")
	);
}

#[test]
fn pending_tone() {
	let line = StyledLine {
		piece_list: vec![
			Piece::Fragment(DemoState::Ready.into()),
			Piece::Joint(Joint::Space),
			Piece::Fragment(DemoLeaf::new("test-preflight").into()),
		],
		tone: Tone::Pending,
	};
	assert_eq!(
		ansi(GlyphMode::Nerd, true).line(&line),
		"\x1b[36m\x1b[2m\x1b[3m\u{f144}\x1b[0m \x1b[38;2;232;78;49m\x1b[2m\x1b[3m\u{f417} \x1b[0m\x1b[35m\x1b[2m\x1b[3mtest-preflight\x1b[0m"
	);
}

#[test]
fn pending_count_is_dim_italic() {
	let line = StyledLine {
		piece_list: vec![Piece::Fragment(DemoSecret::new("3/5").into())],
		tone: Tone::Pending,
	};
	assert_eq!(
		ansi(GlyphMode::Ascii, true).line(&line),
		"\x1b[2m\x1b[3m3/5\x1b[0m"
	);
}

#[test]
fn line_ending_plain_has_single_reset() {
	let line = StyledLine {
		piece_list: vec![
			Piece::Fragment(DemoState::Ready.into()),
			Piece::Joint(Joint::Space),
		],
		tone: Tone::Normal,
	};
	assert_eq!(
		ansi(GlyphMode::Ascii, true).line(&line),
		"\x1b[36m\x1b[1mREADY\x1b[0m "
	);
}

#[test]
fn same_style_span_shares_one_sequence() {
	let line = StyledLine {
		piece_list: vec![
			Piece::Fragment(DemoLeaf::new("a").into()),
			Piece::Fragment(DemoLeaf::new("b").into()),
		],
		tone: Tone::Normal,
	};
	assert_eq!(
		ansi(GlyphMode::Ascii, true).line(&line),
		"\x1b[35m\x1b[1mab\x1b[0m"
	);
}

#[test]
fn without_color_the_text_has_no_escape() {
	let line = StyledLine {
		piece_list: vec![
			Piece::Fragment(DemoState::Ready.into()),
			Piece::Joint(Joint::Space),
			Piece::Fragment(DemoLeaf::new("a").into()),
		],
		tone: Tone::Pending,
	};
	assert_eq!(ansi(GlyphMode::Ascii, false).line(&line), "READY a");
}

#[test]
fn child_color_never_bleeds_into_the_next_line() {
	let transformed = transform::apply(
		&[TransformId::Default],
		&ChildLine::new(b"\x1b[31mred"),
		ChildStyle::default(),
	);
	assert_eq!(
		ansi(GlyphMode::Ascii, true).line(&StyledLine::child(transformed.into_line().unwrap())),
		"\x1b[31mred\x1b[0m"
	);
}
