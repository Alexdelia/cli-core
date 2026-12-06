use crate::glyph::GlyphMode;
use crate::resource::{self, separator};
use crate::shown_text::ShownText;
use crate::test_support::shown::{ansi_line, markup_line, plain_line};
use crate::{Piece, StyledLine, Tone, label};

fn shown_line(text: &str) -> StyledLine {
	StyledLine {
		piece_list: vec![
			Piece::Fragment(resource::label(label!("a"))),
			Piece::Shown(ShownText::plain(text)),
			Piece::Fragment(separator::bar()),
		],
		tone: Tone::Normal,
	}
}

#[test]
fn shown_text_passes_through_untagged() {
	let line = shown_line("x {y}");
	assert_eq!(
		ansi_line(GlyphMode::Nerd, &line),
		"\x1b[35m\x1b[1ma\x1b[0mx {y}\x1b[2m|\x1b[0m"
	);
	assert_eq!(plain_line(&line), "ax {y}|");
	assert_eq!(markup_line(&line), "{label}a{/}x {{y}}{separator}|{/}");
	assert_eq!(line.redacted(), line);
}
