use std::time::Duration;

use super::row::RowPhase;
use super::state::ReportState;
use crate::layout::{self, LineShape};
use crate::projection::RunState;
use crate::projection::tty::fit_line::fit_line;
use crate::resource::{Command, Label};
use crate::serializer::Ansi;
use crate::styled_line::StyledLine;

#[derive(Clone, Debug)]
pub(crate) enum ActiveLine {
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

pub(crate) fn active_line_list(
	report_state: &ReportState,
	run_state: &RunState,
) -> Vec<ActiveLine> {
	let mut keyed_list: Vec<(u64, ActiveLine)> = report_state
		.row_map
		.values()
		.map(|row| {
			let line = match row.phase() {
				RowPhase::Waiting => ActiveLine::RowWaiting {
					label: row.label().clone(),
				},
				RowPhase::Running => ActiveLine::RowRunning {
					elapsed: Duration::try_from(
						report_state.latest_at.duration_since(row.started_at()),
					)
					.unwrap_or_default(),
					label: row.label().clone(),
				},
			};
			(row.sequence(), line)
		})
		.collect();
	keyed_list.extend(
		report_state
			.trace_map
			.iter()
			.filter_map(|(&id, &sequence)| {
				run_state.task(id).map(|task| {
					(
						sequence,
						ActiveLine::Trace {
							command: task.command().cloned(),
							elapsed: run_state.elapsed(id),
							label: task.label().clone(),
						},
					)
				})
			}),
	);
	keyed_list.sort_by_key(|&(sequence, _)| sequence);
	keyed_list.into_iter().map(|(_, line)| line).collect()
}

pub(crate) fn live_line_list(
	report_state: &ReportState,
	run_state: &RunState,
	serializer: &Ansi,
) -> Vec<String> {
	let line_list: Vec<StyledLine> = active_line_list(report_state, run_state)
		.into_iter()
		.map(|active| match active {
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
