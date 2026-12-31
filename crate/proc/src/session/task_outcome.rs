use std::ops::RangeInclusive;
use std::time::Duration;

use ui::{ChildExit, TaskEnd, TaskId, TaskOutcome};

use super::bounded_run::BoundedRun;
use super::finished::{End, Finished};
use super::refusal::Refusal;
use super::run_hook::RunHook;
use super::run_stop::RunStop;
use super::session_handle::Session;
use crate::error::ProcError;
use crate::program::Program;
use crate::runner::SpawnErrorKind;

const STOPPED_AFTER_EXIT: &str = "stopped reading output held after exit";
const STOPPED_WITHOUT_EXIT: &str = "stopped reading output of a child that never reported its exit";

pub(super) fn call_off(session: &Session<'_>, id: TaskId) -> BoundedRun {
	let stop = RunStop::Stopped;
	let end = TaskEnd {
		outcome: stop.outcome(),
		duration: Duration::ZERO,
		exit: None,
	};
	session
		.journal()
		.finish_task(session.clock().now(), id, end);
	BoundedRun {
		finished: Finished {
			id,
			outcome: stop.outcome(),
			end: End::Exited(None),
			stderr: Vec::new(),
			stdout: Vec::new(),
		},
		leftover_list: Vec::new(),
		stop: Some(stop),
	}
}

pub(super) fn refuse(
	session: &Session<'_>,
	id: TaskId,
	started: Duration,
	argv: Vec<String>,
	refusal: Refusal,
) -> Result<Finished, ProcError> {
	let at = session.clock().now();
	let end = TaskEnd {
		outcome: TaskOutcome::Failed,
		duration: session.clock().elapsed().saturating_sub(started),
		exit: None,
	};
	let (kind, notice) = refusal.into_parts();
	session.journal().error(at, Some(id), notice);
	session.journal().finish_task(at, id, end);
	if kind == SpawnErrorKind::Unrecorded {
		return Err(ProcError::Unrecorded { argv });
	}
	Ok(Finished {
		id,
		outcome: TaskOutcome::Failed,
		end: End::SpawnFailed(kind),
		stderr: Vec::new(),
		stdout: Vec::new(),
	})
}

pub(super) const fn stopped(exited: bool) -> &'static str {
	if exited {
		STOPPED_AFTER_EXIT
	} else {
		STOPPED_WITHOUT_EXIT
	}
}

pub(super) fn settled(
	session: &Session<'_>,
	hook: &RunHook<'_>,
	exit: Option<ChildExit>,
	cancelled: bool,
	program: &Program,
) -> TaskOutcome {
	let abandoned = session.token_tree().kill().is_cancelled();
	if cancelled && !abandoned && session.token_tree().first().is_some_and(hook.accepted) {
		session.accept_interrupt();
		TaskOutcome::Passed
	} else if !cancelled && exit.is_some() && (hook.planned_stop)() {
		TaskOutcome::Passed
	} else {
		outcome(exit, cancelled, program.accepted_exit_list())
	}
}

fn outcome(
	exit: Option<ChildExit>,
	cancelled: bool,
	accepted_exit_list: &[RangeInclusive<i32>],
) -> TaskOutcome {
	let accepted = matches!(exit, Some(ChildExit::Code(code)) if code == 0_i32 || accepted_exit_list.iter().any(|range| range.contains(&code)));
	if accepted && !cancelled {
		TaskOutcome::Passed
	} else {
		TaskOutcome::Failed
	}
}
