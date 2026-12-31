use std::io;
use std::os::fd::{AsFd as _, OwnedFd};

use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::{Errno, read, write};

use super::pty_pair::{OutputProcessing, configure, open_slave, open_terminal};
use crate::real::hang_up::hung_up;

#[test]
fn master_drains_each_line_then_ends_once_every_slave_closes() {
	let (master, slave) = open_terminal(None, OutputProcessing::Off).unwrap();
	assert!(!hung_up(master.as_fd()));
	let _written = write(&slave, b"a\nb\n").unwrap();
	drop(slave);
	assert!(hung_up(master.as_fd()));
	let mut buffer = [0; 16];
	let count = read(&master, &mut buffer).unwrap();
	assert_eq!(&buffer[..count], b"a\nb\n");
	assert_eq!(read(&master, &mut buffer), Err(Errno::IO));
}

#[test]
fn idle_master_would_block() {
	let (master, _slave) = open_terminal(None, OutputProcessing::Off).unwrap();
	let mut buffer = [0; 16];
	assert_eq!(read(&master, &mut buffer), Err(Errno::AGAIN));
}

fn read_line(master: &OwnedFd) -> Vec<u8> {
	let mut line = Vec::new();
	while !line.ends_with(b"\n") {
		let mut waited = [PollFd::new(master, PollFlags::IN)];
		let _ready = poll(&mut waited, None).unwrap();
		let mut buffer = [0; 16];
		let count = read(master, &mut buffer).unwrap();
		line.extend_from_slice(&buffer[..count]);
	}
	line
}

#[test]
fn processed_output_turns_line_feed_into_a_line_end() {
	let (master, slave) = open_terminal(None, OutputProcessing::On).unwrap();
	let _written = write(&slave, b"a\n").unwrap();
	assert_eq!(read_line(&master), b"a\r\n");
}

fn not_a_terminal() -> OwnedFd {
	let (reader, _writer) = io::pipe().unwrap();
	OwnedFd::from(reader)
}

#[test]
fn slave_of_a_descriptor_that_is_not_a_master_is_refused() {
	let _refused = open_slave(&not_a_terminal()).unwrap_err();
}

#[test]
fn configuring_descriptors_that_are_not_a_terminal_is_refused() {
	let result = configure(
		&not_a_terminal(),
		&not_a_terminal(),
		None,
		OutputProcessing::On,
	);
	assert_eq!(result, Err(Errno::NOTTY));
}
