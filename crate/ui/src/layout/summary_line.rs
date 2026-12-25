use std::time::Duration;

use super::verdict::run_verdict;
use super::{LineShape, RunCount};
use crate::event::TaskOutcome;
use crate::piece::Piece;
use crate::resource::{self, separator, tally};
use crate::styled_line::StyledLine;
use crate::tone::Tone;

pub(super) fn ended(mut piece_list: Vec<Piece>, duration_ms: u64, shape: LineShape) -> StyledLine {
	piece_list.push(Piece::Joint(shape.column_joint()));
	piece_list.push(Piece::Fragment(resource::duration(Duration::from_millis(
		duration_ms,
	))));
	StyledLine {
		piece_list,
		tone: Tone::Normal,
	}
}

#[must_use]
pub fn summary(
	outcome: TaskOutcome,
	count: RunCount,
	duration_ms: u64,
	shape: LineShape,
) -> StyledLine {
	ended(verdict_count(outcome, count, shape), duration_ms, shape)
}

pub(super) fn verdict_count(outcome: TaskOutcome, count: RunCount, shape: LineShape) -> Vec<Piece> {
	let mut piece_list = shape.lead(run_verdict(outcome));
	piece_list.extend(
		[
			tally::passed(count.passed),
			separator::bar(),
			tally::failed(count.failed),
			separator::slash(),
			tally::total(count.total),
		]
		.map(Piece::Fragment),
	);
	piece_list
}
