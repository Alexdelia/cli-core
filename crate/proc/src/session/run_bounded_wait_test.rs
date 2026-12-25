use std::time::Duration;

use ui::test_support::run_input::at;
use ui::{Event, TaskOutcome, label};

use super::{BoundedRun, End, RunBound, RunStop, Session};
use crate::error::ProcError;
use crate::program::Program;
use crate::runner::LocalFuture;
use crate::test_support::keyboard_session::paused_interactive_session;
use crate::test_support::passthrough_front::passthrough;
use crate::test_support::raw_keyboard::keyboard;
use crate::test_support::run_task_script::exiting_at;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::finished_list;
use crate::test_support::until::until;

fn stopped_by<'session>(
	session: &'session Session<'_>,
	program: Program,
	stopped: LocalFuture<'session, ()>,
) -> LocalFuture<'session, Result<BoundedRun, ProcError>> {
	let bound = RunBound {
		stopped: Some(stopped),
		..RunBound::default()
	};
	session.run_bounded(label!("waiting"), None, program, bound)
}

#[test]
fn stop_during_the_terminal_wait_spawns_nothing() {
	for waiting in [passthrough(), Program::new("git", "/").attached()] {
		let runner = ScriptedRunner::default().child(&["npm"], exiting_at(second(3), 0));
		let (_master, input) = keyboard();
		let run = paused_interactive_session(&runner, input, async |session| {
			let front = session.run(label!("front"), None, passthrough());
			let stop = session.clock().sleep(second(1));
			let (first, stopped) = tokio::join!(front, stopped_by(session, waiting, stop));
			(first.unwrap().outcome, stopped.unwrap())
		});
		let (first, stopped) = run.run.end.value;
		assert_eq!(first, TaskOutcome::Passed);
		assert_eq!(runner.spawn_list().len(), 1);
		assert_eq!(stopped.stop, Some(RunStop::Stopped));
		assert_eq!(stopped.finished.outcome, TaskOutcome::Skipped);
		assert_eq!(stopped.finished.end, End::Exited(None));
		assert_eq!(
			finished_list(&run.run.record_list).first(),
			Some(&(
				at(1000),
				Event::TaskFinished {
					outcome: TaskOutcome::Skipped,
					duration_ms: 0,
					exit: None,
				}
			))
		);
		assert_eq!(run.run.end.outcome, TaskOutcome::Passed);
	}
}

#[test]
fn stop_after_the_terminal_wait_ends_the_child() {
	let runner = ScriptedRunner::default()
		.child(&["npm"], exiting_at(Duration::ZERO, 0))
		.child(&["npm"], exiting_at(second(60), 0));
	let (_master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let front = session.run(label!("front"), None, passthrough());
		let stop = until(|| runner.spawn_list().len() == 2);
		let (_first, stopped) = tokio::join!(front, stopped_by(session, passthrough(), stop));
		stopped.unwrap()
	});
	assert_eq!(runner.spawn_list().len(), 2);
	assert_eq!(run.run.end.value.stop, Some(RunStop::Stopped));
	assert_eq!(run.run.end.value.finished.outcome, TaskOutcome::Skipped);
}

#[test]
fn cancel_wins_over_a_stop_during_the_terminal_wait() {
	let runner = ScriptedRunner::default().child(&["npm"], exiting_at(second(3), 0));
	let (_master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let front = session.run(label!("front"), None, passthrough());
		let cancelling = async {
			session.clock().sleep(second(1)).await;
			session.cancel();
		};
		let stop = session.clock().sleep(second(1));
		let ((), _first, stopped) = tokio::join!(
			biased;
			cancelling,
			front,
			stopped_by(session, passthrough(), stop)
		);
		stopped
	});
	assert_eq!(run.run.end.value, Err(ProcError::Cancelled));
}
