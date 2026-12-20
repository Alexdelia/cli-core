use crate::error::ProcError;
use crate::program::Program;
use crate::test_support::keyboard_session::{
	paused_interactive_session, paused_prompted_keyboard_session,
};
use crate::test_support::passthrough_front::{EXIT, passthrough, question};
use crate::test_support::raw_keyboard::{cooked, keyboard, occurrence_count, until_raw};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::session_script::second;
use crate::test_support::task_record::{finished_seq, seq_where};
use crate::test_support::until::ending;
use std::cell::Cell;
use std::time::Duration;
use ui::test_support::scripted_prompter::ScriptedAnswer;
use ui::{ChildExit, ChildLine, Event, Stream, TaskOutcome, label, resource};

const BYE: &[u8] = b"bye\r\n";

const FOREIGN: &[u8] = b"other";

const HELD: Duration = Duration::from_secs(2);

fn held_front() -> ScriptedChild {
	ScriptedChild::default().exit(HELD, Some(ChildExit::Code(0)))
}

fn unreachable_front() -> ScriptedChild {
	held_front().with_group_gone()
}

#[test]
fn confirm_waits_for_passthrough() {
	let runner = ScriptedRunner::default().child(&["npm"], held_front());
	let (_master, input) = keyboard();
	let answer_list = vec![ScriptedAnswer::Confirm(true)];
	let run = paused_prompted_keyboard_session(&runner, input, answer_list, async |session| {
		let task = session.run(label!("front"), None, passthrough());
		let asked = async {
			let answer = session.confirm(question()).await;
			(answer, session.clock().elapsed())
		};
		let (front, (answer, answered_at)) = tokio::join!(task, asked);
		(front.unwrap().id, answer.unwrap(), answered_at)
	});
	let (front, answer, answered_at) = run.run.end.value;
	assert!(answer);
	assert!(answered_at >= HELD);
	let mut answered = question();
	answered.push(resource::label(label!("yes")));
	let asked_seq = seq_where(&run.run.record_list, |record| {
		record.event == Event::Info(answered.clone())
	});
	assert!(finished_seq(&run.run.record_list, front) < asked_seq);
}

#[test]
fn attached_waits_for_passthrough() {
	let front_script = ScriptedChild::default().exit(EXIT, Some(ChildExit::Code(0)));
	let commit_script = ScriptedChild::default()
		.with_pid(7)
		.exit(second(1), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default()
		.child(&["npm"], front_script)
		.child(&["git"], commit_script);
	let (master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let front_ended = Cell::new(false);
		let spawned = Cell::new(None);
		let report = |_pid| spawned.set(Some((front_ended.get(), cooked(&master))));
		let task = ending(
			&front_ended,
			session.run(label!("front"), None, passthrough()),
		);
		let attached = Program::new("git", "/").attached();
		let committing = session.run_reporting(label!("commit"), None, attached, &report);
		let (front, commit) = tokio::join!(task, committing);
		(front.unwrap(), commit.unwrap(), spawned.get())
	});
	let (front, commit, spawned) = run.run.end.value;
	assert_eq!(front.outcome, TaskOutcome::Passed);
	assert_eq!(commit.outcome, TaskOutcome::Passed);
	assert_eq!(spawned, Some((true, true)));
}

#[test]
fn foreign_line_held_until_release() {
	let front_script = ScriptedChild::default()
		.raw(HELD, BYE)
		.exit(HELD, Some(ChildExit::Code(0)));
	let beside_script = ScriptedChild::default()
		.chunk(second(1), Stream::Stdout, &["other"])
		.exit(second(1), Some(ChildExit::Code(1)));
	let runner = ScriptedRunner::default()
		.child(&["npm"], front_script)
		.child(&["make"], beside_script);
	let (_master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let task = session.run(label!("front"), None, passthrough());
		let besiding = session.run(label!("beside"), None, Program::new("make", "/"));
		let (front, beside) = tokio::join!(task, besiding);
		(front.unwrap().id, beside.unwrap().id)
	});
	let (front, beside) = run.run.end.value;
	let screen = &run.screen;
	let bye_at = screen
		.windows(BYE.len())
		.position(|window| window == BYE)
		.unwrap();
	assert_eq!(occurrence_count(&screen[..bye_at], FOREIGN), 0);
	assert_eq!(occurrence_count(&screen[bye_at..], FOREIGN), 1);
	let record_list = &run.run.record_list;
	let foreign_seq = seq_where(record_list, |record| {
		record.task == Some(beside)
			&& record.event
				== Event::TaskOutput {
					stream: Stream::Stdout,
					line: ChildLine::new("other"),
				}
	});
	assert!(foreign_seq < finished_seq(record_list, beside));
	assert!(finished_seq(record_list, beside) < finished_seq(record_list, front));
	assert!(run.run_log.contains("other"));
}

#[test]
fn cancel_during_the_lease_wait_ends_it() {
	let runner = ScriptedRunner::default()
		.child(&["npm"], unreachable_front())
		.child(&["npm"], held_front());
	let (master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let first_ended = Cell::new(false);
		let leading = ending(
			&first_ended,
			session.run(label!("front"), None, passthrough()),
		);
		let waiting_run = async {
			let finished = session.run(label!("beside"), None, passthrough()).await;
			(finished, first_ended.get())
		};
		let cancelling = async {
			until_raw(&master, &first_ended).await;
			session.cancel();
		};
		let (first, waiting, ()) = tokio::join!(leading, waiting_run, cancelling);
		(first.map(|done| done.outcome), waiting)
	});
	let (first, (waiting, first_ended)) = run.run.end.value;
	assert_eq!(waiting, Err(ProcError::Cancelled));
	assert!(!first_ended);
	assert_eq!(first, Ok(TaskOutcome::Failed));
	assert_eq!(runner.spawn_list().len(), 1);
}
