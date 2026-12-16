use super::progress::ProgressLine;
use crate::layout::{self, LineShape};
use crate::styled_line::StyledLine;

pub(crate) fn styled_line(line: ProgressLine, shape: LineShape) -> StyledLine {
	match line {
		ProgressLine::Active(row) => layout::report_progress_active(&row, shape),
		ProgressLine::Total { label, progress } => {
			layout::report_progress_total(&label, &progress, shape)
		}
		ProgressLine::Wait(row) => layout::report_progress_waiting(&row, shape),
	}
}
