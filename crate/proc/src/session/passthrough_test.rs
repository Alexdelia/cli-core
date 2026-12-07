use std::cell::Cell;
use std::fs::File;
use std::io::{self, Read as _, Write as _};
use std::os::fd::OwnedFd;
use std::rc::Rc;
use std::time::Duration;

use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::io::write;
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::{ChildExit, ChildLine, Event, Fragment, Stream, TaskOutcome, label, resource};

use crate::error::ProcError;
use crate::program::{Program, Wiring};
use crate::runner::{LocalFuture, Signal};
use crate::session::{End, Finished, Session};
use crate::signal_source::Interrupt;
use crate::test_support::keyboard_session::{
	paused_foreground_session, paused_interactive_session, paused_keyboard_session,
	paused_prompted_foreground_session, paused_prompted_keyboard_session,
};
use crate::test_support::raw_keyboard::{
	child_input, cooked, forwarded, keyboard, occurrence_count, press_all, pressing, until_raw,
};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::task_record::{finished_seq, first_seq, seq_where};
use crate::test_support::until::{ending, until};

const EXIT: Duration = Duration::from_mins(1);
const PASTE: usize = 256 * 1024;
const POLL: Duration = Duration::from_millis(10);
const DRAWN: &[u8] = b"\x1b[1mhi\x1b[0m\r\n";
const BYE: &[u8] = b"bye\r\n";
const FOREIGN: &[u8] = b"other";
const HELD: Duration = Duration::from_secs(2);

fn second(count: u64) -> Duration {
	Duration::from_secs(count)
}

fn front() -> ScriptedChild {
	ScriptedChild::default()
		.raw(Duration::ZERO, DRAWN)
		.chunk(Duration::ZERO, Stream::Stdout, &["\x1b[1mhi\x1b[0m\r"])
		.exit(EXIT, Some(ChildExit::Code(0)))
}

fn passthrough() -> Program {
	Program::new("npm", "/").passthrough()
}

fn wiring_list(runner: &ScriptedRunner) -> Vec<Wiring> {
	runner
		.spawned_list()
		.into_iter()
		.map(|(program, _)| program.wiring())
		.collect()
}

fn sampled_run<'run>(
	session: &'run Session<'_>,
	master: &'run OwnedFd,
) -> LocalFuture<'run, (Result<Finished, ProcError>, bool)> {
	Box::pin(async move {
		let ended = Cell::new(false);
		let task = ending(&ended, session.run(label!("front"), None, passthrough()));
		let sampled = async {
			let mut always_cooked = true;
			while !ended.get() {
				always_cooked &= cooked(master);
				session.clock().sleep(POLL).await;
			}
			always_cooked
		};
		tokio::join!(task, sampled)
	})
}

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

fn held_front() -> ScriptedChild {
	ScriptedChild::default().exit(HELD, Some(ChildExit::Code(0)))
}

fn unreachable_front() -> ScriptedChild {
	held_front().with_group_gone()
}

fn question() -> Vec<Fragment> {
	vec![resource::label(label!("close"))]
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
fn background_at_lease_time_runs_on_pipe_set() {
	let script = ScriptedChild::default().exit(second(1), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["npm"], script);
	let (master, input) = keyboard();
	let in_foreground = Rc::new(Cell::new(true));
	let seen = Rc::clone(&in_foreground);
	let foreground = Box::new(move || seen.get());
	let run = paused_foreground_session(&runner, input, foreground, async |session| {
		in_foreground.set(false);
		sampled_run(session, &master).await
	});
	let (finished, cooked_while_running) = run.run.end.value;
	assert_eq!(finished.unwrap().outcome, TaskOutcome::Passed);
	assert!(cooked_while_running);
	assert_eq!(wiring_list(&runner), [Wiring::Pty]);
}

#[test]
fn double_interrupt_cancels_a_child_that_never_reads_a_large_paste() {
	let (_stalled, child_pipe) = io::pipe().unwrap();
	let child_input = OwnedFd::from(child_pipe);
	let status = fcntl_getfl(&child_input).unwrap();
	fcntl_setfl(&child_input, status | OFlags::NONBLOCK).unwrap();
	let _full = File::from(child_input.try_clone().unwrap())
		.write_all(&vec![b'x'; PASTE])
		.unwrap_err();
	let script = front().taking_input(child_input);
	let runner = ScriptedRunner::default().child(&["npm"], script.clone());
	let (master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let clock = session.clock();
		let ended = Cell::new(false);
		let task = ending(&ended, session.run(label!("front"), None, passthrough()));
		let typing = async {
			until_raw(&master, &ended).await;
			press_all(&master, &vec![b'p'; PASTE]).await;
			press_all(&master, b"\x03\x03").await;
			until(|| ended.get()).await;
			clock.elapsed()
		};
		tokio::join!(task, typing)
	});
	let (finished, ended_at) = run.run.end.value;
	assert!(ended_at < EXIT);
	let run_value = finished;
	assert_eq!(
		run_value.map(|done| done.end),
		Ok(End::Exited(Some(ChildExit::Signal(15))))
	);
	assert_eq!(run.run.end.interrupt, Some(Interrupt::Interrupt));
	assert_eq!(
		run.run
			.end
			.interrupt
			.map(|interrupt| 128_i32.saturating_add(interrupt.number())),
		Some(130_i32)
	);
	assert!(cooked(&master));
	assert!(matches!(
		script.signal_list().as_slice(),
		[(_, Signal::Terminate)]
	));
}

#[test]
fn passthrough_off_a_terminal_screen_leaves_the_keyboard_alone() {
	let script = ScriptedChild::default().exit(second(1), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["npm"], script);
	let (master, input) = keyboard();
	let run = paused_keyboard_session(&runner, input, false, async |session| {
		sampled_run(session, &master).await
	});
	let (finished, cooked_while_running) = run.run.end.value;
	assert_eq!(finished.unwrap().outcome, TaskOutcome::Passed);
	assert!(cooked_while_running);
	assert_eq!(wiring_list(&runner), [Wiring::Pipe]);
}

#[test]
fn background_confirm_is_no_terminal() {
	let runner = ScriptedRunner::default();
	let (_master, input) = keyboard();
	let prompter = ScriptedPrompter::new(vec![ScriptedAnswer::Confirm(true)]);
	let asked = prompter.asked();
	let background = Box::new(|| false);
	let run =
		paused_prompted_foreground_session(&runner, input, background, prompter, async |session| {
			session.confirm(question()).await
		});
	let answer = run.run.end.value;
	assert_eq!(format!("{answer:?}"), "Err(NoTerminal)");
	assert_eq!(asked.fragment_list(), Vec::<Vec<Fragment>>::new());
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

#[test]
fn background_during_the_flush_runs_on_pipe_set() {
	let script = ScriptedChild::default().exit(second(1), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["npm"], script);
	let (master, input) = keyboard();
	let in_foreground = Rc::new(Cell::new(true));
	let flipped_once_leased = Rc::clone(&in_foreground);
	let foreground = Box::new(move || flipped_once_leased.replace(false));
	let run = paused_foreground_session(&runner, input, foreground, async |session| {
		sampled_run(session, &master).await
	});
	let (finished, cooked_while_running) = run.run.end.value;
	assert_eq!(finished.unwrap().outcome, TaskOutcome::Passed);
	assert!(cooked_while_running);
	assert!(!in_foreground.get());
	assert_eq!(wiring_list(&runner), [Wiring::Pty]);
}

#[test]
fn attached_program_interactive_flag_is_pinned() {
	let commit = ScriptedChild::default().exit(second(1), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["git"], commit);
	let (_master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let attached = Program::new("git", "/").attached();
		session.run(label!("commit"), None, attached).await
	});
	assert_eq!(run.run.end.value.unwrap().outcome, TaskOutcome::Passed);
	let spawned: Vec<Program> = runner
		.spawned_list()
		.into_iter()
		.map(|(program, _)| program)
		.collect();
	let not_interactive = Program::new("git", "/").attached().on_terminal(true);
	assert_ne!(not_interactive, not_interactive.clone().interactive(true));
	assert_eq!(spawned, [not_interactive]);
}
