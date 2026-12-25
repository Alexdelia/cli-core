use std::time::Duration;

use clock::{Clock as _, ManualClock};
use jiff::Timestamp;
use tokio::task::yield_now;
use ui::test_support::run_input::at;
use ui::{Event, Record, Stream, TaskId, TaskOutcome, label};

use super::{Session, TaskHandle};
use crate::runner::LocalFuture;
use crate::test_support::keyboard_session::paused_interactive_session;
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::{manual_clock_session, paused_session};
use crate::test_support::raw_keyboard::{keyboard, occurrence_count};
use crate::test_support::scripted_runner::ScriptedRunner;

fn task_tick_list(record_list: &[Record]) -> Vec<(Timestamp, TaskId)> {
	record_list
		.iter()
		.filter(|record| record.event == Event::Tick)
		.filter_map(|record| record.task.map(|task| (record.at, task)))
		.collect()
}

fn print_after<'print>(
	session: &'print Session<'_>,
	task: &'print TaskHandle<'_>,
	pause: Duration,
) -> LocalFuture<'print, ()> {
	Box::pin(async move {
		session.clock().sleep(pause).await;
		task.output(Stream::Stdout, "line\n");
	})
}

#[test]
fn last_output_of_a_burst_is_followed_by_one_tick() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let task = session.task(label!("check"), None).unwrap();
		for pause in [0, 10, 10] {
			print_after(session, &task, millisecond(pause)).await;
		}
		session.clock().sleep(millisecond(500)).await;
		print_after(session, &task, millisecond(0)).await;
		session.clock().sleep(millisecond(100)).await;
		let _finished = task.finish(TaskOutcome::Passed);
	});
	assert_eq!(
		task_tick_list(&run.record_list),
		[(at(70), TaskId(0)), (at(570), TaskId(0))]
	);
}

#[test]
fn last_output_of_a_burst_reaches_the_screen_before_the_beat() {
	let runner = ScriptedRunner::default();
	let (_master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let task = session.task(label!("check"), None).unwrap();
		task.output(Stream::Stdout, "first\n");
		session.clock().sleep(millisecond(10)).await;
		task.output(Stream::Stdout, "last\n");
		session.clock().sleep(millisecond(100)).await;
		let _finished = task.finish(TaskOutcome::Passed);
	});
	assert!(occurrence_count(&run.screen, b"last") > 0);
}

#[test]
fn each_task_gets_its_own_tick() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let first = session.task(label!("first"), None).unwrap();
		let second = session.task(label!("second"), None).unwrap();
		print_after(session, &first, millisecond(0)).await;
		print_after(session, &second, millisecond(20)).await;
		session.clock().sleep(millisecond(100)).await;
		let _first = first.finish(TaskOutcome::Passed);
		let _second = second.finish(TaskOutcome::Passed);
	});
	assert_eq!(
		task_tick_list(&run.record_list),
		[(at(50), TaskId(0)), (at(70), TaskId(1))]
	);
}

#[test]
fn finished_task_gets_no_tick() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let task = session.task(label!("check"), None).unwrap();
		print_after(session, &task, millisecond(0)).await;
		session.clock().sleep(millisecond(10)).await;
		let _finished = task.finish(TaskOutcome::Passed);
		session.clock().sleep(millisecond(100)).await;
	});
	assert_eq!(task_tick_list(&run.record_list), []);
}

#[test]
fn manual_clock_ticks_once_the_silence_has_passed() {
	let runner = ScriptedRunner::default();
	let clock = ManualClock::at(at(0));
	let run = manual_clock_session(&runner, &clock, async |session| {
		let task = session.task(label!("check"), None).unwrap();
		task.output(Stream::Stdout, "first\n");
		clock.advance(millisecond(10));
		task.output(Stream::Stdout, "second\n");
		yield_now().await;
		clock.advance(millisecond(49));
		yield_now().await;
		clock.advance(millisecond(1));
		yield_now().await;
		let _finished = task.finish(TaskOutcome::Passed);
	});
	assert_eq!(task_tick_list(&run.record_list), [(at(60), TaskId(0))]);
	assert_eq!(clock.elapsed(), millisecond(60));
}
