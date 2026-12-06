use std::path::Path;

use super::LineShape;
use super::spacing::space_led;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::resource::{self, Label, path, separator, tally};
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[must_use]
pub fn log_pointer(
	label: &Label,
	log: &Path,
	shown: u64,
	total: u64,
	shape: LineShape,
) -> StyledLine {
	let piece_list = match shape {
		LineShape::Log => log_pointer_line(label, log, shown, total),
		LineShape::Terminal => terminal_pointer(log, shown, total),
	};
	StyledLine {
		piece_list,
		tone: Tone::Normal,
	}
}

fn terminal_pointer(log: &Path, shown: u64, total: u64) -> Vec<Piece> {
	let mut piece_list = vec![Piece::Fragment(path::log(log))];
	if shown < total {
		piece_list.push(Piece::Joint(Joint::Tab));
		piece_list.push(Piece::Fragment(resource::count(shown, total)));
	}
	piece_list
}

fn log_pointer_line(label: &Label, log: &Path, shown: u64, total: u64) -> Vec<Piece> {
	let mut piece_list = vec![Piece::Fragment(resource::label(label.clone()))];
	piece_list.extend(space_led([separator::equals(), path::log(log)]));
	if shown < total {
		piece_list.extend(space_led([resource::number(shown)]));
		piece_list.push(Piece::Fragment(separator::slash()));
		piece_list.push(Piece::Fragment(tally::total(total)));
	}
	piece_list
}
