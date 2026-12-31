use std::time::Duration;

use ui::{ChildExit, Event, Level, Record, Stream, TaskOutcome, label};

use crate::program::Program;
use crate::signal_source::Interrupt;
use crate::test_support::debug_record::debug_list;
use crate::test_support::event_kind::{is_task_output, is_task_partial};
use crate::test_support::gate::Gate;
use crate::test_support::gate_waiting_interrupt::GateWaitingInterrupt;
use crate::test_support::paused_run::HeldRun;
use crate::test_support::paused_session::{paused_session_held, paused_session_through};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::summary_outcome::summary_outcome;

const QUEUED_LINE_COUNT: usize = 1000;
const BACKLOG: &str = "proc::journal::backlog";

fn second(count: u64) -> Duration {
	Duration::from_secs(count)
}

fn output_count(record_list: &[Record]) -> usize {
	record_list
		.iter()
		.filter(|record| is_task_output(&record.event))
		.count()
}

fn partial_count(record_list: &[Record]) -> usize {
	record_list
		.iter()
		.filter(|record| is_task_partial(&record.event))
		.count()
}

fn dropped(count: usize) -> (String, String) {
	(
		BACKLOG.to_owned(),
		format!("dropped {count} output lines after a second interrupt"),
	)
}

fn closed_while_held(interrupt_list: Vec<(Duration, Interrupt)>) -> HeldRun<()> {
	let line_list = vec!["y"; QUEUED_LINE_COUNT];
	let script = ScriptedChild::default()
		.chunk_with_partial(Duration::ZERO, Stream::Stdout, &line_list, "1/8")
		.exit(Duration::from_millis(10), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["yes"], script);
	paused_session_held(&runner, interrupt_list, async |session| {
		let _finished = session
			.run(label!("yes"), None, Program::new("yes", "/"))
			.await
			.unwrap();
	})
}

#[test]
fn second_interrupt_during_close_drops_queued_output() {
	let held = closed_while_held(vec![
		(second(1), Interrupt::Interrupt),
		(second(1), Interrupt::Interrupt),
	]);
	let run = held.run;
	assert_eq!(output_count(&run.record_list), 0);
	assert_eq!(partial_count(&run.record_list), 0);
	assert_eq!(debug_list(&run.record_list), [dropped(QUEUED_LINE_COUNT)]);
	let event_list: Vec<&Event> = run.record_list.iter().map(|record| &record.event).collect();
	let (target, message) = dropped(QUEUED_LINE_COUNT);
	assert_eq!(
		event_list[event_list.len() - 3..],
		[
			&Event::TaskFinished {
				outcome: TaskOutcome::Passed,
				duration_ms: 10,
				exit: Some(ChildExit::Code(0)),
			},
			&Event::Debug {
				level: Level::Debug,
				target,
				message,
			},
			&Event::Summary {
				cached: None,
				failed: None,
				outcome: TaskOutcome::Failed,
				passed: 1,
				skipped: None,
				total: 1,
				duration_ms: 10,
				waiting: 0,
			},
		]
	);
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
}

#[test]
fn first_interrupt_during_close_keeps_draining_and_fails_the_run() {
	let held = closed_while_held(vec![(second(1), Interrupt::Terminate)]);
	let run = held.run;
	assert_eq!(output_count(&run.record_list), QUEUED_LINE_COUNT);
	assert_eq!(partial_count(&run.record_list), 1);
	assert_eq!(debug_list(&run.record_list), Vec::<(String, String)>::new());
	assert_eq!(summary_outcome(&run.record_list), Some(TaskOutcome::Failed));
	assert_eq!(run.end.interrupt, Some(Interrupt::Terminate));
}

#[test]
fn interrupt_during_close_makes_exit_summary_and_final_line_agree() {
	let held = closed_while_held(vec![(second(1), Interrupt::Terminate)]);
	assert_eq!(held.run.end.interrupt, Some(Interrupt::Terminate));
	assert_eq!(held.run.end.outcome, TaskOutcome::Failed);
	assert_eq!(
		summary_outcome(&held.run.record_list),
		Some(TaskOutcome::Failed)
	);
	let last_line = held.out.lines().last().unwrap_or_default();
	assert!(last_line.starts_with("KO 1|0/1 "), "{}", held.out);
	assert!(!held.out.contains("OK 1|"), "{}", held.out);
}

#[test]
fn second_interrupt_before_close_drops_queued_output_at_close_start() {
	let script = ScriptedChild::default()
		.ignoring_interrupt()
		.chunk(Duration::ZERO, Stream::Stdout, &["one", "two", "three"])
		.exit(second(60), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["serve"], script);
	let held = paused_session_held(
		&runner,
		vec![
			(second(1), Interrupt::Interrupt),
			(second(2), Interrupt::Interrupt),
		],
		async |session| {
			session
				.run(label!("serve"), None, Program::new("serve", "/"))
				.await
				.unwrap()
		},
	);
	let run = held.run;
	assert_eq!(output_count(&run.record_list), 0);
	assert_eq!(debug_list(&run.record_list).last(), Some(&dropped(3)));
	assert_eq!(summary_outcome(&run.record_list), Some(TaskOutcome::Failed));
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
	let held_out = held.out;
	assert!(
		held_out
			.lines()
			.last()
			.unwrap_or_default()
			.starts_with("KO 0|1/1 "),
		"{held_out}"
	);
}

#[test]
fn interrupt_after_the_summary_is_ignored() {
	let gate = Gate::holding(b"OK 1|");
	let child = ScriptedChild::default().exit(Duration::ZERO, Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["true"], child);
	let interrupt = GateWaitingInterrupt::new(Interrupt::Terminate, second(60), gate.clone());
	let run = paused_session_through(
		&runner,
		&interrupt,
		Box::new(gate.clone()),
		async |session| {
			let _finished = session
				.run(label!("true"), None, Program::new("true", "/"))
				.await
				.unwrap();
		},
	);
	assert_eq!(run.end.interrupt, None);
	assert_eq!(run.end.outcome, TaskOutcome::Passed);
	assert_eq!(summary_outcome(&run.record_list), Some(TaskOutcome::Passed));
	let out = gate.text();
	assert!(
		out.lines()
			.last()
			.unwrap_or_default()
			.starts_with("OK 1|0/1 "),
		"{out}"
	);
}
