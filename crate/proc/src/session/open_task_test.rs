use std::time::Duration;

use ui::test_support::run_input::at;
use ui::{ChildExit, Event, TaskOutcome, label};

use super::{RunBound, RunHook, Session};
use crate::runner::{LocalFuture, Signal};
use crate::test_support::debug_record::debug_message_list;
use crate::test_support::paused_run::PausedRun;
use crate::test_support::paused_session::paused_session;
use crate::test_support::run_task_script::{exiting_at, finished_event};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{finished_list, long_running, program};

fn skipped(duration_ms: u64, exit: Option<ChildExit>) -> Event {
	Event::TaskFinished {
		outcome: TaskOutcome::Skipped,
		duration_ms,
		exit,
	}
}

fn dropped_at<'session, T>(
	session: &'session Session<'_>,
	offset: Duration,
	mut run: LocalFuture<'session, T>,
) -> LocalFuture<'session, bool>
where
	T: 'session,
{
	Box::pin(async move {
		tokio::select! {
			biased;
			() = session.clock().sleep(offset) => true,
			_ = &mut run => false,
		}
	})
}

fn run_dropped_at(offset: Duration, script: &ScriptedChild) -> PausedRun<bool> {
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	paused_session(&runner, async |session| {
		let run = session.run(label!("serve"), None, program("serve"));
		dropped_at(session, offset, run).await
	})
}

#[test]
fn dropped_run_kills_the_group_at_once_and_is_skipped() {
	let script = long_running();
	let run = run_dropped_at(second(1), &script);
	assert!(run.end.value);
	assert_eq!(script.signal_list(), [(second(1), Signal::Kill)]);
	assert_eq!(script.session_kill_list(), [second(1)]);
	assert_eq!(
		finished_list(&run.record_list),
		[(at(1000), skipped(1000, None))]
	);
	assert_eq!(run.end.outcome, TaskOutcome::Passed);
}

#[test]
fn every_way_to_run_kills_on_drop() {
	let hooked = long_running();
	let bounded = long_running();
	let runner = ScriptedRunner::default()
		.child(&["hooked"], hooked.clone())
		.child(&["bounded"], bounded.clone());
	let run = paused_session(&runner, async |session| {
		let first = session.run_hooked(
			label!("hooked"),
			None,
			program("hooked"),
			RunHook::default(),
		);
		let first_dropped = dropped_at(session, second(1), first).await;
		let second_run = session.run_bounded(
			label!("bounded"),
			None,
			program("bounded"),
			RunBound::default(),
		);
		(
			first_dropped,
			dropped_at(session, second(1), second_run).await,
		)
	});
	assert_eq!(run.end.value, (true, true));
	assert_eq!(hooked.signal_list(), [(second(1), Signal::Kill)]);
	assert_eq!(bounded.signal_list(), [(second(2), Signal::Kill)]);
	assert_eq!(finished_list(&run.record_list).len(), 2);
}

#[test]
fn dropped_run_whose_leader_left_kills_a_leftover_only_when_alive() {
	let gone = exiting_at(second(1), 0).holding_output_open();
	let lingering = gone.clone().with_lingering_group();
	for (script, last) in [
		(&gone, (second(1), Signal::Terminate)),
		(&lingering, (second(2), Signal::Kill)),
	] {
		let run = run_dropped_at(second(2), script);
		assert_eq!(script.signal_list().last().copied(), Some(last));
		assert_eq!(
			finished_event(&run.record_list),
			skipped(1000, Some(ChildExit::Code(0)))
		);
	}
}

#[test]
fn dropped_run_reports_a_group_it_cannot_kill() {
	let script = long_running().with_group_gone();
	let run = run_dropped_at(second(1), &script);
	assert_eq!(script.signal_list(), [(second(1), Signal::Kill)]);
	assert_eq!(
		debug_message_list(&run.record_list),
		["cannot kill the process group of a dropped run: No such process (os error 3)"]
	);
}

#[test]
fn dropped_run_whose_leader_was_reaped_signals_nothing() {
	let script = exiting_at(second(1), 0);
	let run = run_dropped_at(second(1), &script);
	assert!(run.end.value);
	assert_eq!(script.signal_list(), Vec::<(Duration, Signal)>::new());
}

#[test]
fn ended_run_signals_nothing_and_finishes_once() {
	let script = exiting_at(second(1), 0);
	let run = run_dropped_at(second(2), &script);
	assert!(!run.end.value);
	assert_eq!(script.signal_list(), Vec::<(Duration, Signal)>::new());
	assert_eq!(script.session_kill_list(), Vec::<Duration>::new());
	assert_eq!(finished_list(&run.record_list).len(), 1);
}
