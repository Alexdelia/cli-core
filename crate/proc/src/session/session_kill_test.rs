use std::time::Duration;

use ui::label;

use super::RunBound;
use crate::program::Program;
use crate::signal_source::Interrupt;
use crate::test_support::paused_session::paused_session_interrupted;
use crate::test_support::run_task_script::exiting_at;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{long_running, program};

fn session_kill_list(
	script: &ScriptedChild,
	requested: Program,
	limit: Option<Duration>,
	interrupt_list: Vec<(Duration, Interrupt)>,
) -> Vec<Duration> {
	let bound = RunBound {
		limit,
		..RunBound::default()
	};
	session_kill_list_of(script, requested, bound, interrupt_list)
}

fn session_kill_list_of(
	script: &ScriptedChild,
	requested: Program,
	bound: RunBound<'_>,
	interrupt_list: Vec<(Duration, Interrupt)>,
) -> Vec<Duration> {
	let runner = ScriptedRunner::default().child(&["tool"], script.clone());
	let _run = paused_session_interrupted(&runner, interrupt_list, async |session| {
		session
			.run_bounded(label!("tool"), None, requested, bound)
			.await
			.unwrap()
	});
	script.session_kill_list()
}

fn interrupted_at_1() -> Vec<(Duration, Interrupt)> {
	vec![(second(1), Interrupt::Interrupt)]
}

#[test]
fn run_ended_by_itself_kills_nothing_of_its_session() {
	let quiet = program("tool").capture_quiet(10);
	for (script, requested) in [
		(exiting_at(second(1), 0), program("tool")),
		(exiting_at(second(1), 1), quiet),
		(
			exiting_at(second(1), 0).holding_output_open(),
			program("tool"),
		),
	] {
		let kill_list = session_kill_list(&script, requested, Some(second(2)), Vec::new());
		assert_eq!(kill_list, Vec::<Duration>::new());
	}
}

#[test]
fn timed_out_run_kills_its_session_once_the_leader_exited() {
	let kill_list = session_kill_list(
		&long_running(),
		program("tool"),
		Some(second(2)),
		Vec::new(),
	);
	assert_eq!(kill_list, [second(2), second(2)]);
}

#[test]
fn group_that_outlives_its_leader_keeps_its_grace_before_the_session_is_killed() {
	let script = long_running().with_lingering_group();
	let kill_list = session_kill_list(&script, program("tool"), Some(second(2)), Vec::new());
	assert_eq!(kill_list.first(), Some(&second(7)));
}

#[test]
fn kill_step_kills_the_session_after_the_group() {
	let script = long_running().ignoring_terminate();
	let kill_list = session_kill_list(&script, program("tool"), Some(second(2)), Vec::new());
	assert_eq!(kill_list.first(), Some(&second(7)));
}

#[test]
fn interrupted_run_kills_its_session_at_the_kill_step_only() {
	let script = long_running();
	let graceful = session_kill_list(&script, program("tool"), None, interrupted_at_1());
	assert_eq!(graceful, Vec::<Duration>::new());
	let stubborn = long_running().ignoring_interrupt();
	let forced = session_kill_list(&stubborn, program("tool"), None, interrupted_at_1());
	assert_eq!(forced, [second(6)]);
}

#[test]
fn interrupted_quiet_run_kills_its_session_once_the_leader_exited() {
	let quiet = program("tool").capture_quiet(100);
	let kill_list = session_kill_list(&long_running(), quiet, None, interrupted_at_1());
	assert_eq!(kill_list, [second(1), second(1)]);
}

#[test]
fn interrupted_run_that_ends_its_leftover_kills_its_session_once_the_leader_exited() {
	let bound = RunBound {
		ends_leftover: true,
		..RunBound::default()
	};
	let kill_list =
		session_kill_list_of(&long_running(), program("tool"), bound, interrupted_at_1());
	assert_eq!(kill_list, [second(1), second(1)]);
}
