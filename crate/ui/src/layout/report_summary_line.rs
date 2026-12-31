use super::summary_line::{ended, verdict_count};
use super::{LineShape, ReportCount};
use crate::event::TaskOutcome;
use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::prose;
use crate::report::WindowedList;
use crate::resource::{self, Label, outcome};
use crate::styled_line::StyledLine;

fn failed_label_list(failed: &WindowedList<Label>) -> Vec<Piece> {
	let mut piece_list: Vec<Piece> = failed
		.shown
		.iter()
		.flat_map(|label| {
			[
				Piece::Joint(Joint::Space),
				Piece::Fragment(resource::label(label.clone())),
			]
		})
		.collect();
	if failed.hidden > 0 && !failed.shown.is_empty() {
		let count = u64::try_from(failed.hidden).unwrap_or(u64::MAX);
		piece_list.push(Piece::Joint(Joint::Space));
		piece_list.push(Piece::Prose(prose!("+{}", resource::number(count))));
	}
	piece_list
}

pub(crate) fn report_failed_summary(
	outcome: TaskOutcome,
	count: ReportCount,
	duration_ms: u64,
	failed: &WindowedList<Label>,
	shape: LineShape,
) -> StyledLine {
	let mut line = report_summary(outcome, count, duration_ms, shape);
	line.piece_list.extend(failed_label_list(failed));
	line
}

#[must_use]
pub fn report_summary(
	outcome: TaskOutcome,
	count: ReportCount,
	duration_ms: u64,
	shape: LineShape,
) -> StyledLine {
	let mut piece_list = verdict_count(outcome, count.run, shape);
	piece_list.extend(unexecuted(outcome::cache(), count.cached));
	piece_list.extend(unexecuted(outcome::skip(), count.skipped));
	piece_list.extend(unexecuted(outcome::wait(), count.waiting));
	ended(piece_list, duration_ms, shape)
}

fn unexecuted(token: Fragment, count: u64) -> Vec<Piece> {
	if count == 0 {
		return Vec::new();
	}
	vec![
		Piece::Joint(Joint::Space),
		Piece::Fragment(token),
		Piece::Joint(Joint::Space),
		Piece::Fragment(resource::number(count)),
	]
}
