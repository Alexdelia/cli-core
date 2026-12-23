use super::summary_line::{ended, verdict_count};
use super::{LineShape, ReportCount};
use crate::event::TaskOutcome;
use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::resource::{self, outcome};
use crate::styled_line::StyledLine;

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
