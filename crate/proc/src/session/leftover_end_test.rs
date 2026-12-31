use std::time::Duration;

use ui::test_support::run_input::at;
use ui::{Stream, TaskOutcome, label};

use super::{BoundedRun, RunBound};
use crate::runner::Signal;
use crate::test_support::event_kind::{is_task_finished, is_task_output};
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_run::PausedRun;
use crate::test_support::paused_session::paused_session;
use crate::test_support::run_task_script::{at_list, exiting_at};
use crate::test_support::running_child::LEFT_PID;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::program;

fn run_ending_its_leftover(script: &ScriptedChild) -> PausedRun<BoundedRun> {
	let runner = ScriptedRunner::default().child(&["tool"], script.clone());
	paused_session(&runner, async |session| {
		let bound = RunBound {
			ends_leftover: true,
			..RunBound::default()
		};
		session
			.run_bounded(label!("tool"), None, program("tool"), bound)
			.await
			.unwrap()
	})
}

#[test]
fn process_that_ends_by_itself_in_the_first_moment_is_not_told_and_not_stopped() {
	let script = exiting_at(second(1), 0).leaving_until(millisecond(1095));
	let run = run_ending_its_leftover(&script);
	assert_eq!(run.end.value.leftover_list, []);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Passed);
	assert_eq!(script.signal_list(), Vec::<(Duration, Signal)>::new());
	assert_eq!(script.session_kill_list(), Vec::<Duration>::new());
	assert_eq!(at_list(&run.record_list, is_task_finished), [at(1100)]);
}

#[test]
fn output_of_the_first_moment_is_read() {
	let script = exiting_at(second(1), 0)
		.chunk(millisecond(1050), Stream::Stdout, &["late"])
		.leaving_until(millisecond(1045));
	let run = run_ending_its_leftover(&script);
	assert_eq!(run.end.value.leftover_list, []);
	assert_eq!(at_list(&run.record_list, is_task_output), [at(1050)]);
}

#[test]
fn process_that_outlives_the_first_moment_is_told_and_stopped() {
	for script in [
		exiting_at(second(1), 0),
		exiting_at(second(1), 0).holding_output_open(),
	] {
		let leaving = script.leaving_until(second(60));
		let run = run_ending_its_leftover(&leaving);
		let pid_list: Vec<u32> = run
			.end
			.value
			.leftover_list
			.iter()
			.map(|leftover| leftover.pid)
			.collect();
		assert_eq!(pid_list, [LEFT_PID]);
		assert_eq!(
			leaving.signal_list().first(),
			Some(&(millisecond(1100), Signal::Terminate))
		);
	}
}
