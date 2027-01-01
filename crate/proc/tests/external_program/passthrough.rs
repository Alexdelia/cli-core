use std::cell::Cell;
use std::fs;
use std::os::fd::OwnedFd;
use std::pin::pin;
use std::rc::Rc;
use std::time::Duration;

use proc::test_support::user_terminal::Cue;
use proc::{End, Finished, Interrupt, ProcError};
use rustix::fs::{OFlags, fcntl_getfl};
use rustix::process::Pid;
use rustix::termios::{LocalModes, tcgetattr};
use ui::test_support::screen::cursor_hidden;
use ui::{ChildExit, ChildLine, Stream, TerminalSize, label};

use crate::real_session::{
	InteractiveRun, Time, bash, live_size, output_list, real_interactive_session,
	real_interactive_session_in, real_interactive_session_probing_stdout,
	real_interactive_session_with_keyboard, real_session,
};

const READY: &[u8] = b"ready\r\n";
const INTERRUPT: &[u8] = b"\x03";
const START_POLL: Duration = Duration::from_millis(10);
const UNREAD: Duration = Duration::from_millis(300);

type Typed = InteractiveRun<Result<Finished, ProcError>>;

fn screen_line(text: &str) -> (Stream, ChildLine) {
	(Stream::Stdout, ChildLine::new(format!("{text}\r")))
}

fn finished(run: &Typed) -> &Finished {
	run.run.value.as_ref().unwrap()
}

fn typed(time: Time, script: &str, cue_list: Vec<(Cue, Vec<u8>)>) -> Typed {
	real_interactive_session(time, live_size(), async |session, user| {
		let task = session.run(label!("bash"), None, bash(script).passthrough());
		user.alongside(session.clock(), task, cue_list).await
	})
}

fn shown_once_ready(key: &[u8]) -> Vec<(Cue, Vec<u8>)> {
	vec![(Cue::Shown(READY), key.to_vec())]
}

#[test]
fn passthrough_forwards_each_key() {
	let run = typed(
		Time::Real,
		"read -r line; echo \"got:$line\"",
		vec![(Cue::Raw, b"abc\r".to_vec())],
	);
	assert_eq!(finished(&run).end, End::Exited(Some(ChildExit::Code(0))));
	assert!(
		run.shows(b"got:abc"),
		"{:?}",
		String::from_utf8_lossy(&run.screen)
	);
	assert!(output_list(&run.run.record_list).contains(&screen_line("got:abc")));
	assert!(run.cooked);
}

#[test]
fn passthrough_child_sees_a_tty() {
	let run = typed(Time::Real, "test -t 0 && echo tty", Vec::new());
	assert_eq!(finished(&run).end, End::Exited(Some(ChildExit::Code(0))));
	assert!(run.shows(b"tty\r\n"));
	assert_eq!(output_list(&run.run.record_list), [screen_line("tty")]);
}

#[test]
fn passthrough_restores_the_terminal_after_child_crash() {
	let run = typed(Time::Real, "printf '\\033[?25l'; kill -KILL $$", Vec::new());
	assert_eq!(finished(&run).end, End::Exited(Some(ChildExit::Signal(9))));
	assert!(run.shows(b"\x1b[?25l"));
	assert!(!cursor_hidden(&run.screen));
	assert!(run.cooked);
}

#[test]
fn passthrough_single_interrupt_reaches_child() {
	let run = typed(
		Time::Real,
		"trap 'echo int; exit 0' INT; echo ready; while ((SECONDS < 30)); do sleep 0.1; done",
		shown_once_ready(INTERRUPT),
	);
	assert_eq!(finished(&run).end, End::Exited(Some(ChildExit::Code(0))));
	assert!(run.shows(b"int\r\n"));
	assert_eq!(run.run.interrupt, None);
	assert!(run.cooked);
}

fn ignoring_interrupt(key: &[u8]) -> (Typed, Pid) {
	let tmp = tempfile::tempdir().unwrap();
	let pid_file = tmp.path().join("pid");
	let script = format!(
		"echo $$ >'{}'; trap '' INT; echo ready; while ((SECONDS < 30)); do sleep 0.1; done",
		pid_file.display()
	);
	let run = typed(Time::Paused, &script, shown_once_ready(key));
	let pid = fs::read_to_string(&pid_file)
		.unwrap()
		.trim()
		.parse()
		.ok()
		.and_then(Pid::from_raw)
		.expect("no child pid");
	(run, pid)
}

fn gone(pid: Pid) -> bool {
	let stat = fs::read_to_string(format!("/proc/{}/stat", pid.as_raw_pid())).unwrap_or_default();
	stat.split_whitespace()
		.nth(2)
		.is_none_or(|state| state == "Z")
}

fn assert_cancelled(run: &Typed, pid: Pid) {
	assert!(
		matches!(
			finished(run).end,
			End::Exited(None | Some(ChildExit::Signal(9_i32 | 15_i32)))
		),
		"{:?}",
		finished(run).end
	);
	assert_eq!(
		run.run
			.interrupt
			.map(|interrupt| 128_i32.saturating_add(interrupt.number())),
		Some(130_i32)
	);
	assert_eq!(run.run.interrupt, Some(Interrupt::Interrupt));
	assert!(run.cooked);
	assert!(gone(pid));
}

#[test]
fn passthrough_double_interrupt_cancels() {
	let (run, pid) = ignoring_interrupt(b"\x03\x03");
	assert_cancelled(&run, pid);
}

#[test]
fn passthrough_child_alive_after_an_interrupt_is_cancelled() {
	let (run, pid) = ignoring_interrupt(INTERRUPT);
	assert_cancelled(&run, pid);
}

#[test]
fn passthrough_off_terminal_falls_back() {
	let script = "[ \"$(readlink /proc/self/fd/0)\" = /dev/null ] && echo null; \
	              [ -t 1 ] || echo pipe";
	let run = real_session(async |session| {
		let program = bash(script).passthrough();
		session.run(label!("bash"), None, program).await
	});
	let finished = run.value.unwrap();
	assert_eq!(finished.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(
		output_list(&run.record_list),
		[
			(Stream::Stdout, ChildLine::new("null")),
			(Stream::Stdout, ChildLine::new("pipe"))
		]
	);
}

#[test]
fn background_at_lease_time_runs_on_pipe_set() {
	let script = "[ \"$(readlink /proc/self/fd/0)\" = /dev/null ] && echo null";
	let in_foreground = Rc::new(Cell::new(true));
	let seen = Rc::clone(&in_foreground);
	let run = real_interactive_session_in(Box::new(move || seen.get()), async |session, user| {
		in_foreground.set(false);
		let task = session.run(label!("bash"), None, bash(script).passthrough());
		user.alongside(session.clock(), task, Vec::new()).await
	});
	assert_eq!(finished(&run).end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(
		output_list(&run.run.record_list),
		[(Stream::Stdout, ChildLine::new("null"))]
	);
	assert!(run.cooked);
}

#[test]
fn passthrough_resize_reaches_child() {
	let resized = TerminalSize {
		rows: 30,
		cols: 100,
	};
	let tmp = tempfile::tempdir().unwrap();
	let started = tmp.path().join("started");
	let script = format!(
		"trap 'stty size; resized=1' WINCH; : >'{}'; i=0; \
		 while [ -z \"$resized\" ] && [ $i -lt 100 ]; do printf '%d\\r' $i; sleep 0.05; \
		 i=$((i+1)); done; echo",
		started.display()
	);
	let size = live_size();
	let terminal = size.clone();
	let run = real_interactive_session(Time::Real, size, async |session, user| {
		let ended = Cell::new(false);
		let task = async {
			let program = bash(&script).passthrough();
			let finished = session.run(label!("bash"), None, program).await;
			ended.set(true);
			finished
		};
		let resize_once_started = async {
			while !ended.get() {
				if started.exists() {
					terminal.set(Some(resized));
					return;
				}
				session.clock().sleep(START_POLL).await;
			}
		};
		let both = async { tokio::join!(task, resize_once_started).0 };
		user.alongside(session.clock(), both, Vec::new()).await
	});
	assert_eq!(finished(&run).end, End::Exited(Some(ChildExit::Code(0))));
	assert!(run.shows(b"30 100\r\n"));
}

#[test]
fn passthrough_stops_forwarding_at_input_end() {
	let run = real_interactive_session_with_keyboard(async |session, user, keyboard| {
		drop(keyboard);
		let task = session.run(label!("bash"), None, bash("sleep 0.2").passthrough());
		user.alongside(session.clock(), task, Vec::new()).await
	});
	assert_eq!(finished(&run).end, End::Exited(Some(ChildExit::Code(0))));
}

#[test]
fn passthrough_keeps_the_parent_output_blocking_through_a_burst() {
	let run = real_interactive_session(Time::Real, live_size(), async |session, user| {
		let program = bash("seq 1 40000").passthrough();
		let mut task = pin!(session.run(label!("bash"), None, program));
		let early = tokio::select! {
			finished = &mut task => Some(finished),
			() = session.clock().sleep(UNREAD) => None,
		};
		match early {
			Some(finished) => finished,
			None => user.alongside(session.clock(), task, Vec::new()).await,
		}
	});
	assert_eq!(finished(&run).end, End::Exited(Some(ChildExit::Code(0))));
	assert!(run.shows(b"40000\r\n"));
}

fn cooked(terminal: &OwnedFd) -> bool {
	tcgetattr(terminal).is_ok_and(|mode| {
		mode.local_modes
			.contains(LocalModes::ICANON | LocalModes::ECHO)
	})
}

#[test]
fn passthrough_leaves_the_parent_output_blocking() {
	let run = real_interactive_session_probing_stdout(async |session, user, stdout| {
		let clock = session.clock();
		let program = bash("sleep 0.5").passthrough();
		let task = session.run(label!("bash"), None, program);
		let sampled = async {
			while cooked(stdout) {
				clock.sleep(START_POLL).await;
			}
			fcntl_getfl(stdout).map(|status| !status.contains(OFlags::NONBLOCK))
		};
		let both = async { tokio::join!(task, sampled) };
		user.alongside(clock, both, Vec::new()).await
	});
	let (finished_task, blocking) = run.run.value;
	assert_eq!(
		finished_task.map(|done| done.end),
		Ok(End::Exited(Some(ChildExit::Code(0))))
	);
	assert_eq!(blocking, Ok(true));
}
