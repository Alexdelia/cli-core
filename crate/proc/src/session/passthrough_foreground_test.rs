use crate::program::Wiring;
use crate::runner::Signal;
use crate::session::End;
use crate::signal_source::Interrupt;
use crate::test_support::keyboard_session::paused_interactive_session;
use crate::test_support::passthrough_front::{DRAWN, EXIT, front, passthrough, wiring_list};
use crate::test_support::raw_keyboard::{
	child_input, cooked, forwarded, keyboard, pressing, until_raw,
};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::session_script::second;
use crate::test_support::task_record::{finished_seq, first_seq};
use crate::test_support::until::{ending, until};
use rustix::io::write;
use std::cell::Cell;
use std::io::{self, Read as _};
use std::os::fd::OwnedFd;
use std::time::Duration;
use ui::{ChildExit, ChildLine, Event, Stream, TaskOutcome, label};

#[test]
fn passthrough_draws_the_child_and_double_interrupt_terminates_it() {
	let (mut forwarded, child_input) = io::pipe().unwrap();
	let script = front().taking_input(OwnedFd::from(child_input));
	let runner = ScriptedRunner::default().child(&["npm"], script.clone());
	let (master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let task = session.run(label!("front"), None, passthrough());
		let finished = pressing(&master, b"\x03\x03", task).await.unwrap();
		(finished, session.clock().elapsed())
	});
	let (finished, ended_at) = run.run.end.value;
	assert_eq!(finished.outcome, TaskOutcome::Failed);
	assert_eq!(run.run.end.interrupt, Some(Interrupt::Interrupt));
	assert_eq!(script.signal_list(), [(ended_at, Signal::Terminate)]);
	assert!(cooked(&master));
	let mut key = [0; 2];
	forwarded.read_exact(&mut key).unwrap();
	assert_eq!(&key, b"\x03\x03");
	assert!(
		run.screen
			.windows(DRAWN.len())
			.any(|window| window == DRAWN)
	);
	assert!(run.run.record_list.iter().any(|record| record.event
		== Event::TaskOutput {
			stream: Stream::Stdout,
			line: ChildLine::new("\x1b[1mhi\x1b[0m\r"),
		}));
}

#[test]
fn passthrough_child_alive_after_the_five_second_grace_is_terminated() {
	let (reader, writer) = child_input();
	let script = front().taking_input(writer);
	let runner = ScriptedRunner::default().child(&["npm"], script.clone());
	let (master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let clock = session.clock();
		let ended = Cell::new(false);
		let task = ending(&ended, session.run(label!("front"), None, passthrough()));
		let typing = async {
			until_raw(&master, &ended).await;
			let _written = write(&master, b"\x03").unwrap();
			until(|| forwarded(&reader).is_some()).await;
			clock.elapsed()
		};
		tokio::join!(task, typing)
	});
	let (finished, read_at) = run.run.end.value;
	let _done = finished.unwrap();
	assert_eq!(run.run.end.interrupt, Some(Interrupt::Interrupt));
	assert_eq!(
		script.signal_list(),
		[(read_at.saturating_add(second(5)), Signal::Terminate)]
	);
}

#[test]
fn passthrough_stops_forwarding_once_the_keyboard_is_gone() {
	let (reader, writer) = child_input();
	let script = ScriptedChild::default()
		.exit(EXIT, Some(ChildExit::Code(0)))
		.taking_input(writer);
	let runner = ScriptedRunner::default().child(&["npm"], script.clone());
	let (master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let ended = Cell::new(false);
		let task = ending(&ended, session.run(label!("front"), None, passthrough()));
		let close = async {
			until_raw(&master, &ended).await;
			drop(master);
			until(|| forwarded(&reader) == Some(Vec::new())).await;
			session.clock().elapsed()
		};
		tokio::join!(task, close)
	});
	let (finished, stopped_at) = run.run.end.value;
	assert!(stopped_at < EXIT);
	let run_value = finished;
	assert_eq!(run_value.map(|done| done.outcome), Ok(TaskOutcome::Passed));
	assert_eq!(run.run.end.interrupt, None);
	assert_eq!(script.signal_list(), Vec::<(Duration, Signal)>::new());
}

#[test]
fn cancel_gives_the_terminal_back_while_the_child_is_still_alive() {
	let script = front().with_group_gone();
	let runner = ScriptedRunner::default().child(&["npm"], script.clone());
	let (master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let clock = session.clock();
		let ended = Cell::new(false);
		let task = ending(&ended, session.run(label!("front"), None, passthrough()));
		let watching = async {
			until_raw(&master, &ended).await;
			let _written = write(&master, b"\x03\x03").unwrap();
			until(|| !script.signal_list().is_empty()).await;
			(cooked(&master), ended.get(), clock.elapsed())
		};
		tokio::join!(task, watching)
	});
	let (finished, (cooked_in_grace, ended_in_grace, signaled_at)) = run.run.end.value;
	assert!(cooked_in_grace);
	assert!(!ended_in_grace);
	assert!(signaled_at < EXIT);
	assert_eq!(finished.unwrap().end, End::Exited(None));
}

#[test]
fn second_passthrough_waits_for_the_terminal() {
	let first_child = ScriptedChild::default().exit(second(2), Some(ChildExit::Code(0)));
	let second_child = ScriptedChild::default().exit(second(1), Some(ChildExit::Code(0)));
	let third_child = ScriptedChild::default().exit(second(1), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default()
		.child(&["npm"], first_child)
		.child(&["npm"], second_child)
		.child(&["npm"], third_child);
	let (master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let held = session.run(label!("front"), None, passthrough());
		let besiding = session.run(label!("beside"), None, passthrough());
		let (first_done, beside_done) = tokio::join!(held, besiding);
		let after = session.run(label!("after"), None, passthrough()).await;
		[first_done, beside_done, after].map(Result::unwrap)
	});
	let first = &run.run.end.value[0];
	let beside = &run.run.end.value[1];
	assert_eq!(
		run.run
			.end
			.value
			.each_ref()
			.map(|finished| finished.outcome),
		[TaskOutcome::Passed; 3]
	);
	assert_eq!(wiring_list(&runner), [Wiring::Passthrough; 3]);
	assert!(
		finished_seq(&run.run.record_list, first.id) < first_seq(&run.run.record_list, beside.id)
	);
	assert!(cooked(&master));
}
