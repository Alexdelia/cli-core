use std::time::Duration;

use ui::{ChildExit, Event, Record, Stream, TaskOutcome, label};

use super::run_hook::RunHook;
use super::session_handle::Session;
use crate::program::Program;
use crate::runner::LocalFuture;
use crate::runner::Signal;
use crate::signal_source::Interrupt;
use crate::test_support::event_kind::{is_summary, is_task_finished};
use crate::test_support::paused_session::paused_session_interrupted;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;

fn second(count: u64) -> Duration {
	Duration::from_secs(count)
}

fn millisecond(count: u64) -> Duration {
	Duration::from_millis(count)
}

fn long_running() -> ScriptedChild {
	ScriptedChild::default()
		.chunk(second(0), Stream::Stdout, &["working"])
		.exit(second(60), Some(ChildExit::Code(0)))
		.with_pid(4242)
}

fn terminate_only(interrupt: Interrupt) -> bool {
	interrupt == Interrupt::Terminate
}

fn closing_pair(record_list: &[Record]) -> Vec<Event> {
	let event_list: Vec<Event> = record_list
		.iter()
		.map(|record| record.event.clone())
		.collect();
	let from = event_list.len().saturating_sub(2);
	event_list[from..].to_vec()
}

fn ended(outcome: TaskOutcome, duration_ms: u64, signal: Signal) -> Event {
	Event::TaskFinished {
		outcome,
		duration_ms,
		exit: Some(ChildExit::Signal(signal.number())),
	}
}

fn summary(outcome: TaskOutcome, passed: u64, duration_ms: u64) -> Event {
	Event::Summary {
		cached: None,
		failed: None,
		outcome,
		passed,
		skipped: None,
		total: 1,
		duration_ms,
		waiting: 0,
	}
}

fn served<'session>(session: &'session Session<'_>) -> LocalFuture<'session, TaskOutcome> {
	Box::pin(async move {
		session
			.run_hooked(
				label!("serve"),
				None,
				Program::new("serve", "/"),
				RunHook {
					accepted: &terminate_only,
					..RunHook::default()
				},
			)
			.await
			.unwrap()
			.outcome
	})
}

fn accepting_run(script: ScriptedChild, interrupt: Interrupt) -> (Vec<Event>, TaskOutcome) {
	let runner = ScriptedRunner::default().child(&["serve"], script);
	let run = paused_session_interrupted(&runner, vec![(second(1), interrupt)], async |session| {
		served(session).await
	});
	assert_eq!(run.end.interrupt, Some(interrupt));
	assert_eq!(run.end.value, run.end.outcome);
	(closing_pair(&run.record_list), run.end.outcome)
}

#[test]
fn accepted_terminate_passes_the_task_and_the_run() {
	let (closing, outcome) = accepting_run(long_running(), Interrupt::Terminate);
	assert_eq!(
		closing,
		[
			ended(TaskOutcome::Passed, 1000, Signal::Terminate),
			summary(TaskOutcome::Passed, 1, 1000),
		]
	);
	assert_eq!(outcome, TaskOutcome::Passed);
}

#[test]
fn accepted_terminate_killed_after_grace_passes() {
	let (closing, outcome) =
		accepting_run(long_running().ignoring_terminate(), Interrupt::Terminate);
	assert_eq!(
		closing,
		[
			ended(TaskOutcome::Passed, 6000, Signal::Kill),
			summary(TaskOutcome::Passed, 1, 6000),
		]
	);
	assert_eq!(outcome, TaskOutcome::Passed);
}

#[test]
fn refused_interrupt_fails_the_task_and_the_run() {
	let (closing, outcome) = accepting_run(long_running(), Interrupt::Interrupt);
	assert_eq!(
		closing,
		[
			ended(TaskOutcome::Failed, 1000, Signal::Interrupt),
			summary(TaskOutcome::Failed, 0, 1000),
		]
	);
	assert_eq!(outcome, TaskOutcome::Failed);
}

#[test]
fn child_failing_before_an_accepted_terminate_stays_failed() {
	let script = ScriptedChild::default().exit(millisecond(500), Some(ChildExit::Code(3)));
	let runner = ScriptedRunner::default().child(&["serve"], script);
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Terminate)],
		async |session| {
			let outcome = served(session).await;
			session.clock().sleep(second(1)).await;
			outcome
		},
	);
	assert_eq!(run.end.value, TaskOutcome::Failed);
	assert_eq!(run.end.interrupt, Some(Interrupt::Terminate));
	assert_eq!(
		closing_pair(&run.record_list),
		[
			Event::TaskFinished {
				outcome: TaskOutcome::Failed,
				duration_ms: 500,
				exit: Some(ChildExit::Code(3)),
			},
			summary(TaskOutcome::Failed, 0, 1500),
		]
	);
}

#[test]
fn failed_task_keeps_an_accepted_run_ko() {
	let failing = ScriptedChild::default().exit(second(0), Some(ChildExit::Code(1)));
	let runner = ScriptedRunner::default()
		.child(&["fail"], failing)
		.child(&["serve"], long_running());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Terminate)],
		async |session| {
			let failed = session
				.run(label!("fail"), None, Program::new("fail", "/"))
				.await
				.unwrap()
				.outcome;
			(failed, served(session).await)
		},
	);
	assert_eq!(run.end.value, (TaskOutcome::Failed, TaskOutcome::Passed));
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
	assert_eq!(
		closing_pair(&run.record_list),
		[
			ended(TaskOutcome::Passed, 1000, Signal::Terminate),
			Event::Summary {
				cached: None,
				failed: None,
				outcome: TaskOutcome::Failed,
				passed: 1,
				skipped: None,
				total: 2,
				duration_ms: 1000,
				waiting: 0,
			},
		]
	);
}

#[test]
fn abandoned_run_fails_the_accepted_task() {
	let runner = ScriptedRunner::default().child(&["serve"], long_running().ignoring_terminate());
	let run = paused_session_interrupted(
		&runner,
		vec![
			(second(1), Interrupt::Terminate),
			(second(2), Interrupt::Interrupt),
		],
		async |session| served(session).await,
	);
	assert_eq!(run.end.value, TaskOutcome::Failed);
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
	let ended_list: Vec<Event> = run
		.record_list
		.iter()
		.map(|record| record.event.clone())
		.filter(|event| is_task_finished(event) || is_summary(event))
		.collect();
	assert_eq!(
		ended_list,
		[
			ended(TaskOutcome::Failed, 2000, Signal::Kill),
			summary(TaskOutcome::Failed, 0, 2000),
		]
	);
}
