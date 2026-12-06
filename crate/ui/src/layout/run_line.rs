use std::path::Path;
use std::time::Duration;

use super::LineShape;
use super::verdict::run_verdict;
use crate::fragment::Fragment;
use crate::piece::Piece;
use crate::resource::{self, Outcome, path, scope};
use crate::run_dir::RunSummary;
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[must_use]
pub fn run_line(summary: &RunSummary, shape: LineShape) -> StyledLine {
	let mut piece_list = shape.lead(run_lead(summary));
	piece_list.push(Piece::Fragment(run_name(summary)));
	for column in run_column_list(summary) {
		piece_list.push(Piece::Joint(shape.column_joint()));
		piece_list.push(Piece::Fragment(column));
	}
	StyledLine {
		piece_list,
		tone: Tone::Normal,
	}
}

pub(crate) fn run_column_list(summary: &RunSummary) -> Vec<Fragment> {
	let scope_label = summary
		.scope
		.as_ref()
		.map(|run_scope| scope::label(&run_scope.label));
	let duration = summary
		.duration_ms
		.map(|duration_ms| resource::duration(Duration::from_millis(duration_ms)));
	scope_label.into_iter().chain(duration).collect()
}

pub(crate) fn run_lead(summary: &RunSummary) -> Outcome {
	summary.outcome.map_or(Outcome::Run, run_verdict)
}

pub(crate) fn run_name(summary: &RunSummary) -> Fragment {
	path::file(Path::new(&summary.name))
}
