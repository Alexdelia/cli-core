use std::time::Duration;

use super::detail;
use super::diagnostic_budget::DiagnosticBudget;
use super::notice_line::{notice_line_list, runner_line_list};
use super::row::{NoticeKind, RowState};
use super::row_finding::RowFinding;
use crate::event::Notice;
use crate::layout::{self, LineShape};
use crate::projection::fit::Fit;
use crate::prose;
use crate::report::{ReportConfig, ReportOutcome, WindowedList};
use crate::resource::{self, word};
use crate::styled_line::StyledLine;

#[derive(Clone, Copy, Debug)]
pub(crate) struct LineShapes {
	pub diagnostic: LineShape,
	pub main: LineShape,
}

#[derive(Clone, Debug)]
pub(crate) struct ReportLine {
	pub diagnostic: bool,
	pub fit: Fit,
	pub line: StyledLine,
}

impl ReportLine {
	pub(crate) const fn cut(line: StyledLine) -> Self {
		Self {
			diagnostic: false,
			fit: Fit::Cut,
			line,
		}
	}

	pub(crate) const fn diagnostic(line: StyledLine) -> Self {
		Self {
			diagnostic: true,
			fit: Fit::Whole,
			line,
		}
	}

	pub(crate) const fn whole(line: StyledLine) -> Self {
		Self {
			diagnostic: false,
			fit: Fit::Whole,
			line,
		}
	}
}

fn failing_line_list(failing: &WindowedList<Notice>, shapes: LineShapes) -> Vec<ReportLine> {
	let mut line_list: Vec<ReportLine> = failing
		.shown
		.iter()
		.flat_map(|notice| notice_line_list(NoticeKind::Error, notice, shapes))
		.collect();
	if failing.hidden > 0 {
		let more = hidden_notice(failing.hidden);
		line_list.extend(notice_line_list(NoticeKind::Error, &more, shapes));
	}
	line_list
}

fn hidden_notice(hidden: usize) -> Notice {
	let count = u64::try_from(hidden).unwrap_or(u64::MAX);
	Notice::from(prose!("+{} {}", resource::number(count), word::more()))
}

pub(crate) fn row_block(
	config: ReportConfig,
	budget: &mut DiagnosticBudget,
	row: &RowState,
	outcome: ReportOutcome,
	duration_ms: u64,
	shapes: LineShapes,
) -> Vec<ReportLine> {
	let finding = RowFinding::select(config, budget, row);
	let mut line_list = vec![ReportLine::cut(layout::report_row(
		outcome,
		row.label(),
		Some(Duration::from_millis(duration_ms)),
		shapes.main,
	))];
	line_list.extend(failing_line_list(&finding.failing, shapes));
	line_list.extend(runner_line_list(row.runner(), shapes));
	line_list.extend(detail::detail_line_list(&finding.detail, shapes));
	if let Some(pointer) = row.pointer() {
		line_list.push(ReportLine::whole(layout::report_log_pointer(
			pointer,
			shapes.main,
		)));
	}
	for notice in &finding.untouched {
		line_list.extend(notice_line_list(NoticeKind::Warn, notice, shapes));
	}
	if config.verbose {
		for fragment_list in row.info_list() {
			line_list.push(ReportLine::whole(layout::info(fragment_list, shapes.main)));
		}
	}
	line_list
}
