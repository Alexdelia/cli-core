use std::cell::RefCell;
use std::future;
use std::task::Poll;
use std::time::Duration;

use rustix::io::Errno;
use ui::test_support::run_input::at;
use ui::{ChildExit, ChildLine, Event, TaskOutcome, label};

use super::{BoundedRun, End, RunBound, RunHook, RunStop};
use crate::runner::{Signal, SpawnError, SpawnErrorKind};
use crate::test_support::debug_record::debug_message_list;
use crate::test_support::paused_run::PausedRun;
use crate::test_support::paused_session::paused_session;
use crate::test_support::run_task_script::exiting_at;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{finished_list, long_running, program};

const STOPPED: &str = "stop asked, terminating the process group";

fn run_until(
	stop_at: Duration,
	limit: Option<Duration>,
	script: &ScriptedChild,
) -> PausedRun<BoundedRun> {
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	paused_session(&runner, async |session| {
		let bound = RunBound {
			limit,
			stopped: Some(session.clock().sleep(stop_at)),
			..RunBound::default()
		};
		session
			.run_bounded(label!("serve"), None, program("serve"), bound)
			.await
			.unwrap()
	})
}

#[test]
fn stop_terminates_the_group_and_skips_the_run() {
	let script = long_running();
	let run = run_until(second(2), None, &script);
	assert_eq!(script.signal_list(), [(second(2), Signal::Terminate)]);
	assert_eq!(run.end.value.stop, Some(RunStop::Stopped));
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Skipped);
	assert_eq!(
		run.end.value.finished.end,
		End::Exited(Some(ChildExit::Signal(15)))
	);
	assert_eq!(
		finished_list(&run.record_list),
		[(
			at(2000),
			Event::TaskFinished {
				outcome: TaskOutcome::Skipped,
				duration_ms: 2000,
				exit: Some(ChildExit::Signal(15)),
			}
		)]
	);
	assert_eq!(debug_message_list(&run.record_list), [STOPPED]);
}

#[test]
fn stopped_run_counts_neither_as_failed_nor_as_passed() {
	let run = run_until(second(2), None, &long_running());
	assert_eq!(run.end.outcome, TaskOutcome::Passed);
	assert_eq!(
		run.record_list.last().map(|record| record.event.clone()),
		Some(Event::Summary {
			cached: None,
			failed: None,
			outcome: TaskOutcome::Passed,
			passed: 0,
			skipped: None,
			total: 1,
			duration_ms: 2000,
			waiting: 0,
		})
	);
}

#[test]
fn stopped_child_ignoring_terminate_is_killed_after_the_grace() {
	let script = long_running().ignoring_terminate();
	let run = run_until(second(2), None, &script);
	assert_eq!(
		script.signal_list(),
		[(second(2), Signal::Terminate), (second(7), Signal::Kill)]
	);
	assert_eq!(run.end.value.stop, Some(RunStop::Stopped));
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Skipped);
}

#[test]
fn stop_due_at_the_spawn_ends_the_child_at_once() {
	let script = long_running();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session(&runner, async |session| {
		let bound = RunBound {
			stopped: Some(Box::pin(future::poll_fn(|_| {
				if runner.spawn_list().is_empty() {
					Poll::Pending
				} else {
					Poll::Ready(())
				}
			}))),
			..RunBound::default()
		};
		session
			.run_bounded(label!("serve"), None, program("serve"), bound)
			.await
			.unwrap()
	});
	assert_eq!(script.signal_list(), [(Duration::ZERO, Signal::Terminate)]);
	assert_eq!(run.end.value.stop, Some(RunStop::Stopped));
}

#[test]
fn stop_asked_before_the_run_spawns_nothing() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let bound = RunBound {
			stopped: Some(Box::pin(future::ready(()))),
			..RunBound::default()
		};
		session
			.run_bounded(label!("serve"), None, program("serve"), bound)
			.await
			.unwrap()
	});
	assert_eq!(runner.spawn_list().len(), 0);
	assert_eq!(run.end.value.stop, Some(RunStop::Stopped));
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Skipped);
	assert_eq!(run.end.value.finished.end, End::Exited(None));
	assert_eq!(finished_list(&run.record_list).len(), 1);
}

#[test]
fn exit_at_the_stop_wins() {
	let script = exiting_at(second(2), 0);
	let run = run_until(second(2), None, &script);
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Passed);
	assert_eq!(script.signal_list(), Vec::<(Duration, Signal)>::new());
}

#[test]
fn first_of_stop_and_limit_is_reported() {
	for (stop_at, stop) in [
		(second(1), RunStop::Stopped),
		(second(2), RunStop::Stopped),
		(second(3), RunStop::TimedOut),
	] {
		let run = run_until(stop_at, Some(second(2)), &long_running());
		assert_eq!(run.end.value.stop, Some(stop));
	}
}

#[test]
fn bounded_run_calls_its_hook() {
	let runner = ScriptedRunner::default().child(&["serve"], long_running());
	let run = paused_session(&runner, async |session| {
		let seen = RefCell::new(Vec::new());
		let line = |line: &ChildLine| seen.borrow_mut().push(line.clone());
		let bound = RunBound {
			hook: RunHook {
				line: &line,
				..RunHook::default()
			},
			limit: Some(second(1)),
			..RunBound::default()
		};
		let _bounded = session
			.run_bounded(label!("serve"), None, program("serve"), bound)
			.await
			.unwrap();
		seen.take()
	});
	assert_eq!(run.end.value, [ChildLine::new("working")]);
}

#[test]
fn refused_spawn_reports_no_stop() {
	let refused = SpawnError::from_io(Errno::NOENT.into());
	let runner = ScriptedRunner::default().failure(&["serve"], refused);
	let run = paused_session(&runner, async |session| {
		session
			.run_bounded(label!("serve"), None, program("serve"), RunBound::default())
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.stop, None);
	assert_eq!(
		run.end.value.finished.end,
		End::SpawnFailed(SpawnErrorKind::NotFound)
	);
}

#[test]
fn run_bound_debug_shows_its_limit_only() {
	let bound = RunBound {
		limit: Some(second(1)),
		..RunBound::default()
	};
	assert_eq!(format!("{bound:?}"), "RunBound { limit: Some(1s), .. }");
}
