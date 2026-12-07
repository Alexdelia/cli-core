use std::time::Duration;

use std::io;

use clock::{Clock as _, ManualClock, SystemClock};
use jiff::Timestamp;
use tokio::task::yield_now;
use ui::test_support::run_input::at;
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::{ChildExit, Event, Record, Stream, TaskId, TaskOutcome, label, resource};

use super::heartbeat::next_beat;
use crate::program::Program;
use crate::signal_source::Interrupt;
use crate::test_support::paused_session::{
	manual_clock_session, paused_session, paused_session_prompted,
};
use crate::test_support::run_input::stdio;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;

fn millisecond(count: u64) -> Duration {
	Duration::from_millis(count)
}

fn program(name: &str) -> Program {
	Program::new(name, "/")
}

fn exiting_at(offset: Duration) -> ScriptedChild {
	ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["started"])
		.exit(offset, Some(ChildExit::Code(0)))
}

fn tick_list(record_list: &[Record]) -> Vec<(Timestamp, Option<TaskId>)> {
	record_list
		.iter()
		.filter(|record| record.event == Event::Tick)
		.map(|record| (record.at, record.task))
		.collect()
}

fn run_tick_at_list(record_list: &[Record]) -> Vec<Timestamp> {
	tick_list(record_list)
		.into_iter()
		.filter_map(|(at, task)| task.is_none().then_some(at))
		.collect()
}

#[test]
fn beat_stays_on_whole_second_from_the_start() {
	assert_eq!(
		next_beat(millisecond(300), millisecond(300)),
		millisecond(1300)
	);
	assert_eq!(
		next_beat(millisecond(300), millisecond(1302)),
		millisecond(2300)
	);
	assert_eq!(
		next_beat(millisecond(300), millisecond(5299)),
		millisecond(5300)
	);
}

#[test]
fn attached_task_holding_the_log_gets_no_run_tick() {
	let runner = ScriptedRunner::default()
		.child(&["git"], exiting_at(millisecond(3500)))
		.child(&["build"], exiting_at(millisecond(1200)));
	let run = paused_session(&runner, async |session| {
		let _finished = session
			.run(label!("commit"), None, program("git").attached())
			.await
			.unwrap();
		session
			.run(label!("build"), None, program("build"))
			.await
			.unwrap()
	});
	assert_eq!(run_tick_at_list(&run.record_list), [at(4000)]);
}

#[test]
fn waiting_ask_holds_back_the_run_tick() {
	let runner = ScriptedRunner::default().child(&["build"], exiting_at(millisecond(5000)));
	let waiting = stdio(Box::new(io::sink())).with_prompter(Box::new(ScriptedPrompter::new(vec![
		ScriptedAnswer::WaitUntilInterrupted,
	])));
	let interrupt_list = vec![(millisecond(2500), Interrupt::Interrupt)];
	let run = paused_session_prompted(&runner, waiting, interrupt_list, async |session| {
		tokio::join!(
			session.run(label!("build"), None, program("build")),
			session.confirm(vec![resource::label(label!("continue"))]),
		)
	});
	assert_eq!(run_tick_at_list(&run.record_list), []);
}

#[test]
fn manual_clock_ticks_only_when_advanced_past_a_beat() {
	let runner = ScriptedRunner::default();
	let clock = ManualClock::at(at(0));
	let run = manual_clock_session(&runner, &clock, async |session| {
		let task = session.task(label!("remove"), None).unwrap();
		clock.advance(millisecond(2500));
		yield_now().await;
		clock.advance(millisecond(1000));
		yield_now().await;
		assert_eq!(task.finish(TaskOutcome::Passed), TaskId(0));
	});
	assert_eq!(tick_list(&run.record_list), [(at(3500), None)]);
	assert_eq!(clock.elapsed(), millisecond(3500));
}

#[test]
fn silent_task_gets_a_run_tick_every_second() {
	let runner = ScriptedRunner::default().child(&["build"], exiting_at(millisecond(3500)));
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, program("build"))
			.await
			.unwrap()
	});
	assert_eq!(
		tick_list(&run.record_list),
		[
			(at(50), Some(TaskId(0))),
			(at(1000), None),
			(at(2000), None),
			(at(3000), None),
		]
	);
}

#[test]
fn parallel_task_shares_one_run_tick_per_second() {
	let runner = ScriptedRunner::default()
		.child(&["build"], exiting_at(millisecond(2500)))
		.child(&["test"], exiting_at(millisecond(2500)));
	let run = paused_session(&runner, async |session| {
		tokio::join!(
			session.run(label!("build"), None, program("build")),
			session.run(label!("test"), None, program("test")),
		)
	});
	assert_eq!(run_tick_at_list(&run.record_list), [at(1000), at(2000)]);
}

#[test]
fn no_run_tick_while_no_task_runs() {
	let runner = ScriptedRunner::default().child(&["build"], exiting_at(millisecond(500)));
	let run = paused_session(&runner, async |session| {
		let timer = SystemClock::at(at(0));
		timer.sleep(millisecond(2500)).await;
		let _finished = session
			.run(label!("build"), None, program("build"))
			.await
			.unwrap();
		timer.sleep(millisecond(2500)).await;
	});
	assert_eq!(tick_list(&run.record_list), [(at(2550), Some(TaskId(0)))]);
}

#[test]
fn handle_task_gets_each_run_tick_until_it_finishes() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let timer = SystemClock::at(at(0));
		let task = session.task(label!("remove"), None).unwrap();
		timer.sleep(millisecond(2500)).await;
		assert_eq!(task.finish(TaskOutcome::Passed), TaskId(0));
		timer.sleep(millisecond(2500)).await;
	});
	assert_eq!(
		tick_list(&run.record_list),
		[(at(1000), None), (at(2000), None)]
	);
}
