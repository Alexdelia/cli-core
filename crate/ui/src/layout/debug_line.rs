use crate::joint::Joint;
use crate::level::Level;
use crate::piece::Piece;
use crate::resource::{debug, keyword};
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[must_use]
pub fn debug(level: Level, target: &str, message: &str) -> StyledLine {
	let mut piece_list = vec![
		Piece::Fragment(keyword::debug()),
		Piece::Joint(Joint::Colon),
		Piece::Joint(Joint::Space),
	];
	if level != Level::Debug {
		piece_list.extend([
			Piece::Fragment(debug::level(level)),
			Piece::Joint(Joint::Space),
		]);
	}
	piece_list.extend([
		Piece::Fragment(debug::target(target)),
		Piece::Joint(Joint::Colon),
		Piece::Joint(Joint::Space),
		Piece::Fragment(debug::message(message)),
	]);
	StyledLine {
		piece_list,
		tone: Tone::Normal,
	}
}
