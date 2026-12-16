use std::time::Duration;

use jiff::Timestamp;

use super::progress::{self, ProgressLine};
use super::progress_line;
use super::row::{RowPhase, RowState};
use super::state::ReportState;
use crate::layout::{self, LineShape};
use crate::projection::RunState;
use crate::projection::tty::fit_line::fit_line;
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

pub(crate) fn live_line_list(
	report_state: &ReportState,
	run_state: &RunState,
	serializer: &Ansi,
) -> Vec<String> {
	let line_list: Vec<StyledLine> = active_line_list(report_state, run_state)
		.into_iter()
		.map(|active| match active {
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
		})
		.collect();
	let size = run_state.size();
	let clipped = size.map_or(0, |known| {
		line_list.len().saturating_sub(usize::from(known.rows))
	});
	let col_count = size.map(|known| usize::from(known.cols));
	line_list
		.into_iter()
		.skip(clipped)
		.map(|line| fit_line(serializer, &line, col_count))
		.collect()
}
