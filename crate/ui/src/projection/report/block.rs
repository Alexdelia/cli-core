use std::time::Duration;

use super::detail;
use super::row::{NoticeKind, RowState};
use crate::event::{Notice, TaskOutcome};
use crate::layout::{self, LineShape, RunCount};
use crate::projection::fit::Fit;
use crate::prose;
use crate::report::{DiagnosticWindow, ReportConfig, ReportOutcome};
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

fn hidden_notice(hidden: usize) -> Notice {
	let count = u64::try_from(hidden).unwrap_or(u64::MAX);
	Notice::from(prose!("+{} {}", resource::number(count), word::more()))
}

pub(crate) fn row_block(
	config: ReportConfig,
	row: &RowState,
	outcome: ReportOutcome,
	duration_ms: u64,
	shapes: LineShapes,
) -> Vec<ReportLine> {
	let window = DiagnosticWindow::new(config);
	let selection = window.select(row.failing().to_vec(), row.untouched().to_vec());
	let mut line_list = vec![ReportLine::cut(layout::report_row(
		outcome,
		row.label(),
		Some(Duration::from_millis(duration_ms)),
		shapes.main,
	))];
	for notice in &selection.failing.shown {
		line_list.extend(
			layout::error(notice, shapes.diagnostic)
				.into_iter()
				.map(ReportLine::diagnostic),
		);
	}
	if selection.failing.hidden > 0 {
		let more = hidden_notice(selection.failing.hidden);
		line_list.extend(
			layout::error(&more, shapes.diagnostic)
				.into_iter()
				.map(ReportLine::diagnostic),
		);
	}
	for runner in row.runner() {
		let rendered = match runner.kind {
			NoticeKind::Error => layout::error(&runner.notice, shapes.diagnostic),
			NoticeKind::Warn => layout::warn(&runner.notice, shapes.diagnostic),
		};
		line_list.extend(rendered.into_iter().map(ReportLine::diagnostic));
	}
	if let Some(pointer) = row.pointer() {
		line_list.push(ReportLine::whole(layout::report_log_pointer(
			pointer,
			shapes.main,
		)));
	}
	for notice in &selection.untouched {
		line_list.extend(
			layout::warn(notice, shapes.diagnostic)
				.into_iter()
				.map(ReportLine::diagnostic),
		);
	}
	line_list.extend(detail::detail_line_list(row.detail_list(), config, shapes));
	if config.verbose {
		for fragment_list in row.info_list() {
			line_list.push(ReportLine::whole(layout::info(fragment_list, shapes.main)));
		}
	}
	line_list
}

pub(crate) fn summary_line(
	failed: Option<u64>,
	outcome: TaskOutcome,
	passed: u64,
	total: u64,
	duration_ms: u64,
	shapes: LineShapes,
) -> ReportLine {
	let count = RunCount {
		failed: failed.unwrap_or(0),
		passed,
		total,
	};
	ReportLine::cut(layout::summary(outcome, count, duration_ms, shapes.main))
}
