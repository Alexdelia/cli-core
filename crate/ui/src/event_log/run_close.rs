use std::time::Duration;

use super::log_error::LogError;
use super::recorder::Recorder;
use super::run_tally::RunTally;
use super::task_input::TaskEnd;
#[cfg(feature = "report")]
use crate::ReportOutcome;
use crate::event::{Event, TaskId, TaskOutcome};

pub(super) fn close(
	recorder: &mut Recorder<'_>,
	tally: &mut RunTally,
	forced_failure: bool,
	duration: Duration,
) -> Result<TaskOutcome, LogError> {
	let mut result = Ok(());
	#[cfg(feature = "report")]
	for id in tally.take_report_open() {
		tally.report_finished(id, ReportOutcome::Skipped);
		let finished = Event::ReportRowFinished {
			duration_ms: 0,
			outcome: ReportOutcome::Skipped,
		};
		result = result.and_then(|()| recorder.emit(Some(id.0), finished));
	}
	for (id, started_at) in tally.take_running() {
		let end = TaskEnd {
			duration: recorder.since(started_at),
			exit: None,
			outcome: TaskOutcome::Failed,
		};
		let finished = finish_running(recorder, tally, id, end);
		result = result.and(finished);
	}
	let settled = recorder.flush();
	let outcome = tally.outcome(forced_failure);
	let summarized = recorder.emit(None, tally.summary(outcome, millisecond(duration)));
	let flushed = recorder.flush();
	result
		.and(settled)
		.and(summarized)
		.and(flushed)
		.map(|()| outcome)
}

pub(super) fn finish_running(
	recorder: &mut Recorder<'_>,
	tally: &mut RunTally,
	id: TaskId,
	end: TaskEnd,
) -> Result<(), LogError> {
	tally.count(end.outcome);
	let finished = Event::TaskFinished {
		duration_ms: millisecond(end.duration),
		exit: end.exit,
		outcome: end.outcome,
	};
	recorder.emit(Some(id), finished)
}

fn millisecond(duration: Duration) -> u64 {
	u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}
