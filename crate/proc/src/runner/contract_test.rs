use std::io;
use std::path::Path;
use std::pin::pin;

use clock::{Clock, SystemClock};
use ui::TerminalSize;
use ui::test_support::run_input::at;

use super::{Child, ChildEvent, LocalFuture, Runner, Signal, SpawnError};
use crate::program::Program;
use crate::test_support::poll_once::poll_once;

#[derive(Default)]
struct StubChild {
	signal_list: Vec<Signal>,
}

impl Child for StubChild {
	fn group_alive(&self) -> bool {
		false
	}

	fn next(&mut self) -> LocalFuture<'_, Option<ChildEvent>> {
		Box::pin(async { Some(ChildEvent::Exited(None)) })
	}

	fn pid(&self) -> Option<u32> {
		Some(7)
	}

	fn resize(&mut self, _size: TerminalSize) -> io::Result<()> {
		Ok(())
	}

	fn signal(&mut self, signal: Signal) -> io::Result<()> {
		self.signal_list.push(signal);
		Ok(())
	}
}

struct StubRunner;

impl Runner for StubRunner {
	fn check_directory(&self, _cwd: &Path) -> io::Result<()> {
		Ok(())
	}

	fn spawn<'clock>(
		&self,
		_program: &Program,
		_size: Option<TerminalSize>,
		_clock: &'clock dyn Clock,
	) -> Result<Box<dyn Child + 'clock>, SpawnError> {
		Ok(Box::new(StubChild::default()))
	}
}

#[test]
fn leader_signal_defaults_to_the_child_signal() {
	let mut child = StubChild::default();
	child.signal_leader(Signal::Terminate).unwrap();
	assert_eq!(child.signal_list, [Signal::Terminate]);
}

#[test]
fn leader_child_signal_defaults_to_the_leader_signal() {
	let mut child = StubChild::default();
	child.signal_leader_child(Signal::Kill).unwrap();
	assert_eq!(child.signal_list, [Signal::Kill]);
}

#[test]
fn child_reports_no_early_exit_by_default() {
	assert!(!StubChild::default().has_exited());
}

#[test]
fn child_is_not_limited_to_its_group_by_default() {
	assert!(!StubChild::default().is_group_only());
}

#[test]
fn child_without_a_known_session_signals_nothing_for_it() {
	let mut child = StubChild::default();
	let leftover = poll_once(pin!(child.leftover(&[7])));
	assert_eq!(leftover, Some(Vec::new()));
	child.tell_session(&[7]);
	assert!(!child.terminate_leftover());
	assert!(!child.leftover_alive());
	assert!(!child.noted_alive());
	child.note_session(Signal::Kill);
	child.kill_session();
	assert_eq!(child.signal_list, []);
}

#[test]
fn child_hands_out_no_input_by_default() {
	assert!(StubChild::default().take_input().is_none());
}

#[test]
fn runner_hands_out_a_boxed_child() {
	let clock = SystemClock::at(at(0));
	let program = Program::new("demo", "/");
	let mut child = StubRunner.spawn(&program, None, &clock).unwrap();
	StubRunner.check_directory(program.cwd()).unwrap();
	assert_eq!(child.pid(), Some(7));
	assert!(!child.group_alive());
	child.resize(TerminalSize { cols: 80, rows: 24 }).unwrap();
	assert_eq!(
		poll_once(pin!(child.next())),
		Some(Some(ChildEvent::Exited(None)))
	);
}
