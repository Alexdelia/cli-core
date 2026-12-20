use crate::error::ProcError;
use crate::program::{Program, Wiring};
use crate::runner::{LocalFuture, Signal};
use crate::session::{End, Finished, Session};
use crate::signal_source::Interrupt;
use crate::test_support::keyboard_session::{
	paused_foreground_session, paused_interactive_session, paused_keyboard_session,
	paused_prompted_foreground_session,
};
use crate::test_support::passthrough_front::{EXIT, front, passthrough, question, wiring_list};
use crate::test_support::raw_keyboard::{cooked, keyboard, press_all, until_raw};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::session_script::second;
use crate::test_support::until::{ending, until};
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use std::cell::Cell;
use std::fs::File;
use std::io::{self, Write as _};
use std::os::fd::OwnedFd;
use std::rc::Rc;
use std::time::Duration;
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::{ChildExit, Fragment, TaskOutcome, label};

const PASTE: usize = 256 * 1024;

const POLL: Duration = Duration::from_millis(10);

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
