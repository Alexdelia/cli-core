use super::{Mode, StreamColor};
use crate::event::Stream;
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::resource::outcome;
use crate::test_support::demo_leaf::DemoLeaf;
use crate::test_support::demo_theme::DEMO_APP;
use crate::test_support::preset_mode::{MARKUP, PLAIN, TTY};
use crate::{Fragment, Piece, StyledLine, Tone};

#[test]
fn serializer_follows_the_stream_color() {
	let stderr_only = Mode {
		color: StreamColor {
			stderr: true,
			stdout: false,
		},
		..PLAIN
	};
	let line = StyledLine {
		piece_list: vec![Piece::Fragment(outcome::ko())],
		tone: Tone::Normal,
	};
	assert!(
		!stderr_only
			.serializer(Stream::Stdout)
			.line(&line)
			.contains('\x1b')
	);
	assert!(
		stderr_only
			.serializer(Stream::Stderr)
			.line(&line)
			.contains('\x1b')
	);
	let live_without_color = Mode {
		live: true,
		..PLAIN
	};
	assert!(
		!live_without_color
			.serializer(Stream::Stdout)
			.line(&line)
			.contains('\x1b')
	);
	assert_eq!(
		MARKUP.serializer(Stream::Stdout).line(&line),
		"{outcome}KO{/}"
	);
}

#[test]
fn glyph_on_a_stream_is_the_glyph_its_serializer_draws() {
	let nerd = Mode {
		glyph: GlyphMode::Nerd,
		..TTY
	};
	assert_eq!(nerd.glyph_on(Stream::Stderr), GlyphMode::Nerd);
	assert_eq!(nerd.glyph_on(Stream::Stdout), GlyphMode::Nerd);
	let log = Mode {
		stderr_shape: LineShape::Log,
		..nerd
	};
	assert_eq!(log.glyph_on(Stream::Stderr), GlyphMode::Ascii);
	let markup = Mode {
		markup: true,
		..nerd
	};
	assert_eq!(markup.glyph_on(Stream::Stderr), GlyphMode::Ascii);
	let uncolored = Mode {
		color: StreamColor {
			stderr: false,
			stdout: true,
		},
		..nerd
	};
	assert_eq!(uncolored.glyph_on(Stream::Stderr), GlyphMode::Ascii);
	assert!(uncolored.color_on(Stream::Stdout));
	assert!(!uncolored.color_on(Stream::Stderr));
}

#[test]
fn serializer_reads_the_mode_theme() {
	let line = StyledLine {
		piece_list: vec![Piece::Fragment(Fragment::from(DemoLeaf::new("x")))],
		tone: Tone::Normal,
	};
	let colored = Mode {
		theme: &DEMO_APP,
		..TTY
	};
	assert_eq!(
		colored.serializer(Stream::Stdout).line(&line),
		"\x1b[34mx\x1b[0m"
	);
	let markup = Mode {
		theme: &DEMO_APP,
		..MARKUP
	};
	assert_eq!(markup.serializer(Stream::Stdout).line(&line), "{demo}x{/}");
}
