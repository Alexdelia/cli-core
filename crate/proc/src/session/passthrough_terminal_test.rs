use std::fs::File;
use std::io::{self, Read as _};
use std::os::fd::{AsFd as _, OwnedFd};
use std::pin::pin;

use clock::SystemClock;
use rustix::io::write;

use super::passthrough_terminal::PassthroughTerminal;
use crate::real::pty_pair::{OutputProcessing, open_terminal};
use crate::test_support::poll_once::poll_once;
use crate::test_support::trace_recorder::TraceRecorder;

#[tokio::test]
async fn terminal_that_cannot_pass_through_stays_idle() {
	let recorder = TraceRecorder::hold();
	let tmp = tempfile::NamedTempFile::new().unwrap();
	let file = File::open(tmp.path()).unwrap();
	let mut terminal = PassthroughTerminal::start(file.as_fd(), None);
	assert!(!terminal.active());
	assert_eq!(
		recorder.message_list(),
		["cannot pass the terminal through: Inappropriate ioctl for device (os error 25)"]
	);
	assert!(poll_once(pin!(terminal.next())).is_none());
	assert!(!PassthroughTerminal::idle().active());
}

#[tokio::test]
async fn passthrough_drops_ctrl_z() {
	let clock = SystemClock::start();
	let (keyboard, input) = open_terminal(None, OutputProcessing::On).unwrap();
	let (mut reader, writer) = io::pipe().unwrap();
	let mut terminal = PassthroughTerminal::start(input.as_fd(), Some(OwnedFd::from(writer)));
	assert!(!terminal.forward(b"a\x1ab\x1a", &clock));
	let _written = write(&keyboard, b"k").unwrap();
	let _event = terminal.next().await;
	assert!(!terminal.forward(b"\x03", &clock));
	assert!(terminal.forward(b"\x1a\x03", &clock));
	terminal.stop();
	let mut forwarded = Vec::new();
	let _read = reader.read_to_end(&mut forwarded).unwrap();
	assert_eq!(forwarded, b"ab");
}

#[tokio::test]
async fn interrupt_rule_counts_each_interrupt_around_a_ctrl_z() {
	let clock = SystemClock::start();
	assert!(!PassthroughTerminal::idle().forward(b"\x1a", &clock));
	assert!(!PassthroughTerminal::idle().forward(b"\x1a\x03\x1a", &clock));
	assert!(PassthroughTerminal::idle().forward(b"\x03\x1a\x03", &clock));
}
