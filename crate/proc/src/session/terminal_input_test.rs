use std::io;
use std::os::fd::{AsFd as _, OwnedFd};

use rustix::termios::isatty;

use super::terminal_input::{TerminalInput, foreground};
use crate::real::pty_pair::{OutputProcessing, PtyPair};

fn always() -> Box<dyn Fn() -> bool> {
	Box::new(|| true)
}

fn keyboard() -> (PtyPair, OwnedFd) {
	let pair = PtyPair::open(None, OutputProcessing::On).unwrap();
	let input = pair.slave().try_clone().unwrap();
	(pair, input)
}

#[tokio::test]
async fn terminal_input_needs_a_terminal_pair_outside_claude_code() {
	let (_first_pair, first_input) = keyboard();
	let interactive = TerminalInput::interactive(first_input, true, false, always()).unwrap();
	assert!(isatty(interactive.as_fd()));
	let (_second_pair, second_input) = keyboard();
	assert!(TerminalInput::interactive(second_input, true, true, always()).is_none());
	let (_third_pair, third_input) = keyboard();
	assert!(TerminalInput::interactive(third_input, false, false, always()).is_none());
	let (reader, _writer) = io::pipe().unwrap();
	assert!(TerminalInput::interactive(OwnedFd::from(reader), true, false, always()).is_none());
}

#[tokio::test]
async fn terminal_of_another_session_is_not_in_the_foreground() {
	let (_pair, input) = keyboard();
	assert!(!foreground(&input));
}

#[test]
fn process_input_is_never_interactive_inside_claude_code() {
	assert!(TerminalInput::process(true, true).is_none());
}

#[tokio::test]
async fn terminal_input_debug_hides_the_descriptor() {
	let (_pair, input) = keyboard();
	let interactive = TerminalInput::interactive(input, true, false, always()).unwrap();
	assert_eq!(format!("{interactive:?}"), "TerminalInput { .. }");
}
