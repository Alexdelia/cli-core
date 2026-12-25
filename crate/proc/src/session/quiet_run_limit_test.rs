use std::future;
use std::time::Duration;

use ui::{ChildExit, Stream, TaskOutcome, label};

use super::{BoundedRun, RunBound, RunStop};
use crate::runner::Signal;
use crate::signal_source::Interrupt;
use crate::test_support::debug_record::debug_message_list;
use crate::test_support::paused_run::PausedRun;
use crate::test_support::paused_session::{paused_session, paused_session_interrupted};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::program;

const LIMIT: u64 = 4;
const OUTPUT_LIMIT: &str = "output limit passed, terminating the process group";

fn passing_at(offset: Duration) -> ScriptedChild {
	ScriptedChild::default()
		.bytes(second(0), Stream::Stderr, b"e")
		.bytes(offset, Stream::Stdout, b"abcdef")
}

fn quiet_run(
	interrupt_list: Vec<(Duration, Interrupt)>,
	stop_at: Option<Duration>,
	script: &ScriptedChild,
) -> PausedRun<BoundedRun> {
	let runner = ScriptedRunner::default().child(&["tool"], script.clone());
	paused_session_interrupted(&runner, interrupt_list, async |session| {
		let bound = RunBound {
			stopped: Some(match stop_at {
				Some(offset) => session.clock().sleep(offset),
				None => Box::pin(future::pending()),
			}),
			..RunBound::default()
		};
		let quiet = program("tool").capture_quiet(LIMIT);
		session
			.run_bounded(label!("tool"), None, quiet, bound)
			.await
			.unwrap()
	})
}

#[test]
fn output_past_the_limit_terminates_the_group_and_fails_the_run() {
	let script = passing_at(second(1)).exit(second(60), Some(ChildExit::Code(0)));
	let run = quiet_run(Vec::new(), None, &script);
	assert_eq!(script.signal_list(), [(second(1), Signal::Terminate)]);
	assert_eq!(run.end.value.stop, Some(RunStop::OutputLimit));
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Failed);
	assert_eq!(run.end.value.finished.stdout, b"abcd");
	assert_eq!(run.end.value.finished.stderr, b"e");
	assert_eq!(debug_message_list(&run.record_list), [OUTPUT_LIMIT]);
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
}

#[test]
fn child_flooding_through_the_grace_is_killed_and_said_once() {
	let script = ScriptedChild::default()
		.ignoring_terminate()
		.bytes(second(1), Stream::Stdout, b"abcdef")
		.bytes(second(2), Stream::Stdout, b"more")
		.bytes(second(3), Stream::Stderr, b"too much")
		.exit(second(60), Some(ChildExit::Code(0)));
	let run = quiet_run(Vec::new(), None, &script);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Terminate), (second(6), Signal::Kill)]
	);
	assert_eq!(run.end.value.finished.stdout, b"abcd");
	assert_eq!(run.end.value.finished.stderr, b"too ");
	assert_eq!(
		debug_message_list(&run.record_list)
			.iter()
			.filter(|message| *message == OUTPUT_LIMIT)
			.count(),
		1
	);
}

#[test]
fn limit_passed_by_a_child_that_already_exited_still_fails_the_run() {
	let script = passing_at(second(1)).exit(second(1), Some(ChildExit::Code(0)));
	let run = quiet_run(Vec::new(), None, &script);
	assert_eq!(script.signal_list(), []);
	assert_eq!(run.end.value.stop, Some(RunStop::OutputLimit));
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Failed);
}

#[test]
fn stop_asked_before_the_limit_passed_is_kept() {
	let script = passing_at(second(2))
		.ignoring_terminate()
		.exit(second(60), Some(ChildExit::Code(0)));
	let run = quiet_run(Vec::new(), Some(second(1)), &script);
	assert_eq!(run.end.value.stop, Some(RunStop::Stopped));
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Skipped);
	assert_eq!(run.end.value.finished.stdout, b"abcd");
}

#[test]
fn interrupt_wins_over_the_output_limit() {
	let script = passing_at(second(2))
		.ignoring_interrupt()
		.exit(second(60), Some(ChildExit::Code(0)));
	let interrupt_list = vec![(second(1), Interrupt::Interrupt)];
	let run = quiet_run(interrupt_list, None, &script);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Interrupt), (second(6), Signal::Kill)]
	);
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Failed);
}

#[test]
fn plain_run_past_the_limit_is_failed() {
	let script = passing_at(second(1)).exit(second(60), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["tool"], script);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("tool"), None, program("tool").capture_quiet(LIMIT))
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.outcome, TaskOutcome::Failed);
	assert_eq!(run.end.value.stdout, b"abcd");
}
