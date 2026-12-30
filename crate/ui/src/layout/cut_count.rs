use super::LineShape;
use super::spacing::space_led;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::resource::{self, Label, separator, tally};
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[must_use]
pub fn cut_count(label: &Label, shown: u64, total: u64, shape: LineShape) -> StyledLine {
	let piece_list = match shape {
		LineShape::Log => {
			let mut piece_list = vec![Piece::Fragment(resource::label(label.clone()))];
			piece_list.extend(space_led([separator::equals()]));
			piece_list.extend(log_count(shown, total));
			piece_list
		}
		LineShape::Terminal => terminal_count(shown, total),
	};
	StyledLine {
		piece_list,
		tone: Tone::Normal,
	}
}

pub(super) fn log_count(shown: u64, total: u64) -> Vec<Piece> {
	let mut piece_list = space_led([resource::number(shown)]).collect::<Vec<Piece>>();
	piece_list.push(Piece::Fragment(separator::slash()));
	piece_list.push(Piece::Fragment(tally::total(total)));
	piece_list
}

pub(super) fn terminal_count(shown: u64, total: u64) -> Vec<Piece> {
	vec![
		Piece::Joint(Joint::Tab),
		Piece::Fragment(resource::count(shown, total)),
	]
}
