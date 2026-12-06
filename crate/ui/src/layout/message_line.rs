use std::iter;

use super::LineShape;
use super::spacing::{space_joined, space_led};
use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::resource::{keyword, outcome, prompt};
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[must_use]
pub fn info(fragment_list: &[Fragment], shape: LineShape) -> StyledLine {
	let head = match shape {
		LineShape::Log => vec![Piece::Fragment(keyword::info()), Piece::Joint(Joint::Colon)],
		LineShape::Terminal => vec![Piece::Fragment(outcome::info())],
	};
	line(
		head.into_iter()
			.chain(space_led(fragment_list.iter().cloned()))
			.collect(),
	)
}

#[must_use]
pub fn question(fragment_list: &[Fragment]) -> StyledLine {
	line(space_joined(fragment_list.iter().cloned()).collect())
}

pub(crate) fn confirm_prompt(question: &[Fragment]) -> StyledLine {
	let key_led = question
		.iter()
		.cloned()
		.chain(iter::once(prompt::confirm_key()));
	line(
		space_joined(key_led)
			.chain(iter::once(Piece::Joint(Joint::Space)))
			.collect(),
	)
}

const fn line(piece_list: Vec<Piece>) -> StyledLine {
	StyledLine {
		piece_list,
		tone: Tone::Normal,
	}
}
