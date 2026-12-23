use super::block::{LineShapes, ReportLine};
use super::state::{Change, ReportState};
use crate::event::{TaskId, TaskOutcome};
use crate::layout;
use crate::projection::RunState;

pub(crate) fn finished(
	state: &mut ReportState,
	id: TaskId,
	run_state: &RunState,
	outcome: TaskOutcome,
	duration_ms: u64,
	shapes: LineShapes,
) -> Change {
	let _sequence = state.trace_map.remove(&id);
	run_state.task(id).map_or(Change::Refresh, |task| {
		Change::Permanent(vec![ReportLine::cut(layout::task_finished(
			outcome,
			task.label(),
			task.command(),
			duration_ms,
			shapes.main,
		))])
	})
}

pub(crate) fn started(state: &mut ReportState, id: TaskId) -> Change {
	let sequence = state.take_sequence();
	let _absent = state.trace_map.insert(id, sequence);
	Change::Refresh
}
