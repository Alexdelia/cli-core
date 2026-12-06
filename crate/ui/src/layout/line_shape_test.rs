use super::LineShape;
use crate::console::Mode;
use crate::resource::Outcome;
use crate::test_support::preset_mode::{MARKUP, PLAIN, TTY};
use crate::test_support::shown::plain_line;
use crate::{StyledLine, Tone};

#[test]
fn terminal_iff_live() {
	assert_eq!(LineShape::of(TTY), LineShape::Terminal);
	assert_eq!(LineShape::of(PLAIN), LineShape::Log);
	assert_eq!(LineShape::of(MARKUP), LineShape::Log);
	let live_markup = Mode {
		live: true,
		..MARKUP
	};
	assert_eq!(LineShape::of(live_markup), LineShape::Terminal);
}

fn lead(shape: LineShape) -> String {
	plain_line(&StyledLine {
		piece_list: shape.lead(Outcome::Ok),
		tone: Tone::Normal,
	})
}

#[test]
fn only_the_terminal_pads_the_outcome_word() {
	assert_eq!(lead(LineShape::Terminal), "OK   ");
	assert_eq!(lead(LineShape::Log), "OK ");
}
