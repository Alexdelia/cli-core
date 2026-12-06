use super::{LineShape, child_line};
use crate::label;
use crate::shown_text::ShownText;
use crate::test_support::shown::{markup_line, plain_line};
use crate::{Piece, StyledLine, Tone};

fn output() -> StyledLine {
	StyledLine {
		piece_list: vec![Piece::Shown(ShownText::plain("compiling"))],
		tone: Tone::Normal,
	}
}

#[test]
fn log_child_line_names_its_task() {
	let line = child_line(&label!("build"), output(), LineShape::Log);
	assert_eq!(plain_line(&line), "build | compiling");
	assert_eq!(
		markup_line(&line),
		"{label}build{/} {separator}|{/} compiling"
	);
}

#[test]
fn terminal_child_line_is_the_output() {
	let line = child_line(&label!("build"), output(), LineShape::Terminal);
	assert_eq!(line, output());
}
