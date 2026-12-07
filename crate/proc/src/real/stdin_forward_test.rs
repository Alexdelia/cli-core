use std::fs::File;
use std::io::{self, Read as _, Write as _};
use std::os::fd::{AsFd, OwnedFd};

use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::io::write;

use super::stdin_forward::{PENDING_LIMIT, StdinForward};
use crate::real::pty_pair::{OutputProcessing, open_terminal};
use crate::test_support::trace_recorder::TraceRecorder;

const PIPE_FILL: usize = 1 << 20;
const TAIL_ROUND: usize = 8;

fn blocking(input: impl AsFd) -> bool {
	!fcntl_getfl(input).unwrap().contains(OFlags::NONBLOCK)
}

fn keyboard() -> (OwnedFd, OwnedFd) {
	open_terminal(None, OutputProcessing::On).unwrap()
}

fn press(keyboard: &OwnedFd, key: &[u8]) {
	let _written = write(keyboard, key).unwrap();
}

#[tokio::test]
async fn forward_reads_each_key_without_touching_the_shared_input() {
	let (keyboard, input) = keyboard();
	let (mut reader, writer) = io::pipe().unwrap();
	let mut forward = StdinForward::open(input.as_fd(), Some(OwnedFd::from(writer))).unwrap();
	assert!(blocking(&input));
	press(&keyboard, b"a\n");
	let key = forward.key().await.unwrap();
	forward.forward(&key);
	press(&keyboard, b"b\n");
	assert_eq!(forward.key().await, Some(b"b\n".to_vec()));
	let mut forwarded = [0; 2];
	reader.read_exact(&mut forwarded).unwrap();
	assert_eq!(&forwarded, b"a\n");
	drop(keyboard);
	assert_eq!(forward.key().await, None);
}

fn full_pipe() -> (File, OwnedFd) {
	let (reader, writer) = io::pipe().unwrap();
	let writer_fd = OwnedFd::from(writer);
	for end in [reader.as_fd(), writer_fd.as_fd()] {
		let status = fcntl_getfl(end).unwrap();
		fcntl_setfl(end, status | OFlags::NONBLOCK).unwrap();
	}
	let _full = File::from(writer_fd.try_clone().unwrap())
		.write_all(&vec![b'x'; PIPE_FILL])
		.unwrap_err();
	(File::from(OwnedFd::from(reader)), writer_fd)
}

fn drained(reader: &mut File) -> Vec<u8> {
	let mut byte_string = Vec::new();
	let mut chunk = [0; 4096];
	while let Ok(count) = reader.read(&mut chunk) {
		byte_string.extend_from_slice(&chunk[..count]);
	}
	byte_string
}

#[tokio::test]
async fn stalled_master_keeps_key_input_coming_and_a_bounded_tail() {
	let (keyboard, input) = keyboard();
	let (mut reader, writer) = full_pipe();
	let mut forward = StdinForward::open(input.as_fd(), Some(writer)).unwrap();
	forward.forward(&vec![b'y'; PENDING_LIMIT + 5]);
	press(&keyboard, b"d\n");
	assert_eq!(forward.key().await, Some(b"d\n".to_vec()));
	assert!(drained(&mut reader).iter().all(|byte| *byte == b'x'));
	let mut tail = Vec::new();
	for _ in 0..TAIL_ROUND {
		press(&keyboard, b"k\n");
		let _key = forward.key().await;
		tail.extend(drained(&mut reader));
	}
	assert_eq!(tail, vec![b'y'; PENDING_LIMIT]);
}

#[tokio::test]
async fn closed_master_drops_the_input() {
	let recorder = TraceRecorder::hold();
	let (keyboard, input) = keyboard();
	let (reader, writer) = io::pipe().unwrap();
	drop(reader);
	let mut forward = StdinForward::open(input.as_fd(), Some(OwnedFd::from(writer))).unwrap();
	forward.forward(b"lost");
	press(&keyboard, b"k\n");
	assert_eq!(forward.key().await, Some(b"k\n".to_vec()));
	forward.forward(b"lost again");
	press(&keyboard, b"l\n");
	assert_eq!(forward.key().await, Some(b"l\n".to_vec()));
	assert_eq!(
		recorder.message_list(),
		[
			"cannot forward the input to the child: Broken pipe (os error 32)",
			"dropped 10 input bytes the child is not reading"
		]
	);
}

#[tokio::test]
async fn input_that_is_not_a_terminal_is_refused() {
	let tmp = tempfile::NamedTempFile::new().unwrap();
	let file = File::open(tmp.path()).unwrap();
	assert!(StdinForward::open(file.as_fd(), None).is_err());
}
