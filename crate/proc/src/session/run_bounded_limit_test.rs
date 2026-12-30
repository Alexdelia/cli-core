use std::time::Duration;

use tokio::time::advance;
use ui::test_support::run_input::at;
use ui::{ChildExit, Stream, TaskOutcome, label};

use super::{BoundedRun, End, RunBound, RunStop};
use crate::runner::Signal;
use crate::test_support::cancel_script::{KILL_AFTER_GRACE, killed};
use crate::test_support::debug_record::debug_message_list;
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_run::PausedRun;
use crate::test_support::paused_session::paused_session;
use crate::test_support::run_task_script::exiting_at;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{finished_list, long_running, program};

const TIMED_OUT: &str = "time limit passed, terminating the process group";

fn limited(limit: Duration) -> RunBound<'static> {
	RunBound {
		limit: Some(limit),
		..RunBound::default()
	}
}

fn run_within(limit: Duration, script: &ScriptedChild) -> PausedRun<BoundedRun> {
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	paused_session(&runner, async |session| {
		session
			.run_bounded(label!("serve"), None, program("serve"), limited(limit))
			.await
			.unwrap()
	})
}

#[test]
fn limit_terminates_the_group_and_fails_the_run() {
	let script = long_running();
	let run = run_within(second(2), &script);
	assert_eq!(script.signal_list(), [(second(2), Signal::Terminate)]);
	assert_eq!(run.end.value.stop, Some(RunStop::TimedOut));
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Failed);
	assert_eq!(
		run.end.value.finished.end,
		End::Exited(Some(ChildExit::Signal(15)))
	);
	assert_eq!(
		finished_list(&run.record_list),
		[(at(2000), killed(2000, Signal::Terminate))]
	);
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
	assert_eq!(debug_message_list(&run.record_list), [TIMED_OUT]);
}

#[test]
fn child_ignoring_terminate_is_killed_after_the_grace() {
	let script = long_running().ignoring_terminate();
	let run = run_within(second(2), &script);
	assert_eq!(
		script.signal_list(),
		[(second(2), Signal::Terminate), (second(7), Signal::Kill)]
	);
	assert_eq!(run.end.value.stop, Some(RunStop::TimedOut));
	assert_eq!(
		debug_message_list(&run.record_list),
		[TIMED_OUT, KILL_AFTER_GRACE]
	);
}

#[test]
fn grace_of_the_run_replaces_the_usual_one() {
	for (grace, killed_at) in [(second(1), second(3)), (Duration::ZERO, second(2))] {
		let script = long_running().ignoring_terminate();
		let runner = ScriptedRunner::default().child(&["serve"], script.clone());
		let run = paused_session(&runner, async |session| {
			let bound = RunBound {
				grace: Some(grace),
				..limited(second(2))
			};
			session
				.run_bounded(label!("serve"), None, program("serve"), bound)
				.await
				.unwrap()
		});
		assert_eq!(
			script.signal_list(),
			[(second(2), Signal::Terminate), (killed_at, Signal::Kill)]
		);
		assert_eq!(run.end.value.stop, Some(RunStop::TimedOut));
	}
}

#[test]
fn child_exiting_zero_after_the_limit_is_still_timed_out() {
	let script = exiting_at(second(3), 0).ignoring_terminate();
	let run = run_within(second(2), &script);
	assert_eq!(run.end.value.stop, Some(RunStop::TimedOut));
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Failed);
	assert_eq!(
		run.end.value.finished.end,
		End::Exited(Some(ChildExit::Code(0)))
	);
}

#[test]
fn child_exiting_before_the_limit_is_not_stopped() {
	for (code, outcome) in [(0_i32, TaskOutcome::Passed), (1_i32, TaskOutcome::Failed)] {
		let script = exiting_at(second(1), code);
		let run = run_within(second(2), &script);
		assert_eq!(run.end.value.stop, None);
		assert_eq!(run.end.value.finished.outcome, outcome);
		assert_eq!(script.signal_list(), Vec::<(Duration, Signal)>::new());
	}
}

#[test]
fn exit_at_the_limit_wins() {
	let script = exiting_at(second(2), 0);
	let run = run_within(second(2), &script);
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Passed);
	assert_eq!(script.signal_list(), Vec::<(Duration, Signal)>::new());
}

#[test]
fn limit_passing_over_a_leftover_keeps_the_exit() {
	let script = exiting_at(second(1), 0).holding_output_open();
	let run = run_within(second(2), &script);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Terminate), (second(6), Signal::Kill)]
	);
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Passed);
}

#[test]
fn limit_counts_from_the_spawn() {
	let script = long_running();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session(&runner, async |session| {
		session.clock().sleep(second(3)).await;
		session
			.run_bounded(label!("serve"), None, program("serve"), limited(second(2)))
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.stop, Some(RunStop::TimedOut));
	assert_eq!(script.signal_list(), [(second(5), Signal::Terminate)]);
}

#[test]
fn endless_limit_never_passes() {
	let run = run_within(Duration::MAX, &exiting_at(second(1), 0));
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Passed);
}

#[test]
fn output_flood_does_not_starve_the_limit() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["first"])
		.flooding_until(second(60));
	let runner = ScriptedRunner::default().child(&["yes"], script.clone());
	let run = paused_session(&runner, async |session| {
		let advancer = tokio::spawn(async {
			loop {
				advance(millisecond(100)).await;
			}
		});
		let bounded = session
			.run_bounded(label!("yes"), None, program("yes"), limited(second(1)))
			.await
			.unwrap();
		advancer.abort();
		bounded
	});
	assert_eq!(run.end.value.stop, Some(RunStop::TimedOut));
	assert_eq!(script.signal_list(), [(second(1), Signal::Terminate)]);
}
