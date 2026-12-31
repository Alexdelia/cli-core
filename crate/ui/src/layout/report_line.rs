use std::path::Path;
use std::time::Duration;

use super::LineShape;
use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::prose;
use crate::report::ReportOutcome;
use crate::resource::{self, Label, Outcome, path};
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[must_use]
pub fn report_row(
	outcome: ReportOutcome,
	label: &Label,
	duration: Option<Duration>,
	_shape: LineShape,
) -> StyledLine {
	let mut piece_list = lead(outcome_of(outcome));
	piece_list.push(Piece::Fragment(resource::label(label.clone())));
	if outcome.executed()
		&& let Some(shown) = duration
	{
		piece_list.push(Piece::Joint(Joint::Space));
		piece_list.push(Piece::Fragment(resource::duration(shown)));
	}
	StyledLine {
		piece_list,
		tone: Tone::Normal,
	}
}

#[must_use]
pub fn report_waiting(label: &Label, _shape: LineShape) -> StyledLine {
	let mut piece_list = lead(Outcome::Wait);
	piece_list.push(Piece::Fragment(resource::label(label.clone())));
	StyledLine {
		piece_list,
		tone: Tone::Pending,
	}
}

#[must_use]
pub fn report_waiting_count(count: u64, _shape: LineShape) -> StyledLine {
	let mut piece_list = lead(Outcome::Wait);
	piece_list.push(Piece::Fragment(resource::number(count)));
	StyledLine {
		piece_list,
		tone: Tone::Pending,
	}
}

#[must_use]
pub fn report_running(label: &Label, elapsed: Duration, _shape: LineShape) -> StyledLine {
	let mut piece_list = lead(Outcome::Run);
	piece_list.push(Piece::Fragment(resource::label(label.clone())));
	piece_list.push(Piece::Joint(Joint::Space));
	piece_list.push(Piece::Fragment(resource::elapsed(elapsed)));
	StyledLine {
		piece_list,
		tone: Tone::Pending,
	}
}

fn lead(outcome: Outcome) -> Vec<Piece> {
	vec![
		Piece::Fragment(Fragment::from(outcome)),
		Piece::Joint(Joint::Space),
	]
}

#[must_use]
pub fn report_log_pointer(log: &Path, _shape: LineShape) -> StyledLine {
	StyledLine {
		piece_list: vec![Piece::Prose(prose!("log: {}", path::log(log)))],
		tone: Tone::Normal,
	}
}

const fn outcome_of(outcome: ReportOutcome) -> Outcome {
	match outcome {
		ReportOutcome::Cached => Outcome::Cache,
		ReportOutcome::Failed => Outcome::Ko,
		ReportOutcome::Passed => Outcome::Ok,
		ReportOutcome::Skipped => Outcome::Skip,
		ReportOutcome::Waiting => Outcome::Wait,
	}
}
