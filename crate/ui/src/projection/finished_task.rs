use super::diagnostic_block::diagnostic_block;
use super::final_line::FinalLine;
use super::{RunState, TaskState};
use crate::event::{TaskId, TaskOutcome};
use crate::layout::{self, LineShape};
use crate::styled_line::StyledLine;

pub(super) fn finished(
	state: &RunState,
	id: Option<TaskId>,
	outcome: TaskOutcome,
	duration_ms: u64,
	(shape, diagnostic_shape): (LineShape, LineShape),
) -> Vec<FinalLine> {
	let Some((task_id, task)) = id.and_then(|found| state.task(found).map(|task| (found, task)))
	else {
		return Vec::new();
	};
	let failed = outcome == TaskOutcome::Failed;
	let mut line_list = if task.diagnostic_hold().has_diagnostic() {
		diagnostic_block(task, failed, shape, diagnostic_shape)
	} else if failed && task.line_count() > 0 {
		failure_block(state, task_id, task, shape)
	} else {
		Vec::new()
	};
	line_list.push(FinalLine::cut(finished_line(
		task,
		outcome,
		duration_ms,
		shape,
	)));
	line_list
}

fn failure_block(
	state: &RunState,
	id: TaskId,
	task: &TaskState,
	shape: LineShape,
) -> Vec<FinalLine> {
	let tail = state.failure_tail(id);
	let (shown, total) = (tail.shown(), tail.total());
	let head = layout::task_head(task.label(), task.command(), shape);
	let mut line_list = vec![FinalLine::cut(head)];
	line_list.extend(
		tail.into_line_list()
			.into_iter()
			.map(|line| FinalLine::whole(layout::child_line(task.label(), line, shape))),
	);
	let cut = (shown < total).then(|| layout::cut_count(task.label(), shown, total, shape));
	line_list.extend(
		task.kept_log_path()
			.map(|path| layout::log_pointer(task.label(), path, shown, total, shape))
			.or(cut)
			.map(FinalLine::whole),
	);
	line_list
}

pub(crate) fn finished_line(
	task: &TaskState,
	outcome: TaskOutcome,
	duration_ms: u64,
	shape: LineShape,
) -> StyledLine {
	let (label, command) = (task.label(), task.command());
	task.fact()
		.filter(|_| outcome == TaskOutcome::Passed)
		.map_or_else(
			|| layout::task_finished(outcome, label, command, duration_ms, shape),
			|fact| layout::task_known(label, command, fact, duration_ms, shape),
		)
}
