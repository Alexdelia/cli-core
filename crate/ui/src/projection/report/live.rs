use std::time::Duration;

use jiff::Timestamp;

use super::live_window::LiveWindow;
use super::progress::{self, ProgressLine};
use super::progress_line;
use super::row::{RowPhase, RowState};
use super::state::ReportState;
use crate::layout::{self, LineShape};
use crate::projection::RunState;
use crate::projection::fit_line;
use crate::resource::{Command, Label};
use crate::serializer::Ansi;
use crate::styled_line::StyledLine;

#[derive(Clone, Debug)]
pub(crate) enum ActiveLine {
	Progress(ProgressLine),
	RowRunning {
		elapsed: Duration,
		label: Label,
	},
	RowWaiting {
		label: Label,
	},
	Trace {
		command: Option<Command>,
		elapsed: Duration,
		label: Label,
	},
}

impl ActiveLine {
	pub(crate) const fn is_waiting(&self) -> bool {
		matches!(self, Self::Progress(ProgressLine::Wait(_)))
			|| matches!(self, Self::RowWaiting { label: _label })
	}
}

fn active_row_line(row: &RowState, latest_at: Timestamp) -> ActiveLine {
	match row.phase() {
		RowPhase::Waiting => ActiveLine::RowWaiting {
			label: row.label().clone(),
		},
		RowPhase::Running => ActiveLine::RowRunning {
			elapsed: Duration::try_from(latest_at.duration_since(row.started_at()))
				.unwrap_or_default(),
			label: row.label().clone(),
		},
	}
}

fn row_entry_list(row: &RowState, latest_at: Timestamp) -> Vec<(u64, usize, ActiveLine)> {
	row.progress().map_or_else(
		|| vec![(row.sequence(), 0, active_row_line(row, latest_at))],
		|progress| {
			progress::line_list(row.label(), progress)
				.into_iter()
				.enumerate()
				.map(|(offset, line)| (row.sequence(), offset, ActiveLine::Progress(line)))
				.collect()
		},
	)
}

pub(crate) fn active_line_list(
	report_state: &ReportState,
	run_state: &RunState,
) -> Vec<ActiveLine> {
	let mut keyed_list: Vec<(u64, usize, ActiveLine)> = report_state
		.row_map
		.values()
		.flat_map(|row| row_entry_list(row, report_state.latest_at))
		.collect();
	keyed_list.extend(
		report_state
			.trace_map
			.iter()
			.filter_map(|(&id, &sequence)| {
				run_state.task(id).map(|task| {
					(
						sequence,
						0,
						ActiveLine::Trace {
							command: task.command().cloned(),
							elapsed: run_state.elapsed(id),
							label: task.label().clone(),
						},
					)
				})
			}),
	);
	keyed_list.sort_by_key(|&(sequence, offset, _)| (sequence, offset));
	keyed_list.into_iter().map(|(_, _, line)| line).collect()
}

fn styled_line(active: ActiveLine) -> StyledLine {
	match active {
		ActiveLine::Progress(line) => progress_line::styled_line(line, LineShape::Terminal),
		ActiveLine::RowWaiting { label } => layout::report_waiting(&label, LineShape::Terminal),
		ActiveLine::RowRunning { elapsed, label } => {
			layout::report_running(&label, elapsed, LineShape::Terminal)
		}
		ActiveLine::Trace {
			command,
			elapsed,
			label,
		} => layout::task_running(&label, command.as_ref(), elapsed),
	}
}

pub(crate) fn live_line_list(
	report_state: &ReportState,
	run_state: &RunState,
	serializer: &Ansi,
) -> Vec<String> {
	let size = run_state.size();
	let row_count = size.map_or(usize::MAX, |known| usize::from(known.rows));
	let col_count = size.map(|known| usize::from(known.cols));
	let window = LiveWindow::fit(active_line_list(report_state, run_state), row_count);
	let folded = (window.folded_waiting_count > 0).then(|| {
		let count = u64::try_from(window.folded_waiting_count).unwrap_or(u64::MAX);
		layout::report_waiting_count(count, LineShape::Terminal)
	});
	window
		.line_list
		.into_iter()
		.map(styled_line)
		.chain(folded)
		.take(row_count)
		.map(|line| fit_line(serializer, &line, col_count))
		.collect()
}
