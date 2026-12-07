use std::cell::Cell;
use std::io;
use std::time::Duration;

use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::{ChildExit, Event, Fragment, Stdio, TaskOutcome, label, resource};

use crate::program::Program;
use crate::signal_source::Interrupt;
use crate::test_support::keyboard_session::paused_prompted_keyboard_session;
use crate::test_support::paused_session::paused_session_prompted;
use crate::test_support::raw_keyboard::{keyboard, until_raw};
use crate::test_support::run_input::stdio;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::until::ending;

fn question() -> Vec<Fragment> {
	vec![
		resource::label(label!("clean")),
		resource::label(label!("dirty")),
	]
}

fn answering(answer_list: Vec<ScriptedAnswer>) -> Stdio {
	stdio(Box::new(io::sink())).with_prompter(Box::new(ScriptedPrompter::new(answer_list)))
}

fn recorded(record_list: &[ui::Record], event: &Event) -> bool {
	record_list.iter().any(|record| record.event == *event)
}

#[test]
fn session_confirm_round_trips() {
	let runner = ScriptedRunner::default();
	let answered = answering(vec![ScriptedAnswer::Confirm(true)]);
	let run = paused_session_prompted(&runner, answered, Vec::new(), async |session| {
		session.confirm(question()).await
	});
	assert!(run.end.value.unwrap());
	let mut expected = question();
	expected.push(resource::label(label!("yes")));
	assert!(recorded(&run.record_list, &Event::Info(expected)));
}

#[test]
fn session_pick_round_trips() {
	let runner = ScriptedRunner::default();
	let answered = answering(vec![ScriptedAnswer::Pick(Some(1))]);
	let item_list = vec![
		resource::label(label!("demo-1")),
		resource::label(label!("main")),
	];
	let run = paused_session_prompted(&runner, answered, Vec::new(), async |session| {
		session.pick(item_list).await
	});
	assert_eq!(run.end.value.unwrap(), Some(1));
	let expected = Event::Info(vec![resource::label(label!("main"))]);
	assert!(recorded(&run.record_list, &expected));
}

#[test]
fn interrupt_ends_a_waiting_ask() {
	let runner = ScriptedRunner::default();
	let waiting = answering(vec![ScriptedAnswer::WaitUntilInterrupted]);
	let interrupt_list = vec![(Duration::from_secs(1), Interrupt::Interrupt)];
	let run = paused_session_prompted(&runner, waiting, interrupt_list, async |session| {
		session.confirm(question()).await
	});
	let answer = run.end.value;
	assert_eq!(format!("{answer:?}"), "Err(Interrupted)");
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
	let mut cancelled = question();
	cancelled.push(resource::word::cancelled());
	assert!(recorded(&run.record_list, &Event::Info(cancelled)));
}

#[test]
fn interrupt_while_an_attached_run_waits_for_the_terminal_spawns_nothing() {
	let runner = ScriptedRunner::default();
	let waiting = answering(vec![ScriptedAnswer::WaitUntilInterrupted]);
	let interrupt_list = vec![(Duration::from_secs(1), Interrupt::Interrupt)];
	let run = paused_session_prompted(&runner, waiting, interrupt_list, async |session| {
		let attached = Program::new("git", "/").attached();
		tokio::join!(
			session.confirm(question()),
			session.run(label!("commit"), None, attached),
		)
	});
	let (_, attached) = run.end.value;
	assert!(attached.is_err(), "{attached:?}");
	assert_eq!(runner.spawn_list(), Vec::<Vec<String>>::new());
}

#[test]
fn cancelled_confirm_is_interrupted() {
	let script = ScriptedChild::default()
		.with_group_gone()
		.exit(Duration::from_secs(2), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["npm"], script);
	let (master, input) = keyboard();
	let answer_list = vec![ScriptedAnswer::Confirm(true)];
	let run = paused_prompted_keyboard_session(&runner, input, answer_list, async |session| {
		let front_ended = Cell::new(false);
		let passthrough = Program::new("npm", "/").passthrough();
		let front = ending(
			&front_ended,
			session.run(label!("front"), None, passthrough),
		);
		let asked = async {
			let answer = session.confirm(question()).await;
			(answer, front_ended.get())
		};
		let cancelling = async {
			until_raw(&master, &front_ended).await;
			session.cancel();
		};
		tokio::join!(front, asked, cancelling).1
	});
	let (answer, front_ended) = run.run.end.value;
	assert_eq!(format!("{answer:?}"), "Err(Interrupted)");
	assert!(!front_ended);
}
