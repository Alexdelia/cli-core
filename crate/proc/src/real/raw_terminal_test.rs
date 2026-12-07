use std::io;
use std::os::fd::AsFd;

use rustix::termios::{LocalModes, tcgetattr};

use super::raw_terminal::RawTerminal;
use crate::real::pty_pair::{OutputProcessing, PtyPair};

fn cooked(input: impl AsFd) -> bool {
	tcgetattr(input)
		.unwrap()
		.local_modes
		.contains(LocalModes::ICANON | LocalModes::ECHO | LocalModes::ISIG)
}

#[tokio::test]
async fn raw_terminal_is_cooked_again_once_dropped() {
	let pair = PtyPair::open(None, OutputProcessing::On).unwrap();
	assert!(cooked(pair.slave()));
	let raw = RawTerminal::enter(pair.slave().as_fd()).unwrap();
	let mode = tcgetattr(pair.slave()).unwrap();
	assert!(
		!mode
			.local_modes
			.intersects(LocalModes::ICANON | LocalModes::ECHO | LocalModes::ISIG)
	);
	drop(raw);
	assert!(cooked(pair.slave()));
}

#[test]
fn input_that_is_not_a_terminal_is_refused() {
	let (reader, _writer) = io::pipe().unwrap();
	assert!(RawTerminal::enter(reader.as_fd()).is_err());
}
