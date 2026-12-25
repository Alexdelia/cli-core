use std::cell::RefCell;

use ui::{ChildLine, Stream};

use super::quiet_capture::QuietCapture;
use super::run_hook::RunHook;

type LineList = Vec<(Stream, Vec<u8>)>;

struct Kept {
	line_list: LineList,
	stderr: Vec<u8>,
	stdout: Vec<u8>,
	within: Vec<bool>,
}

fn kept(limit: u64, read_list: &[(Stream, &[u8])]) -> Kept {
	let seen = RefCell::new(Vec::new());
	let see = |stream: Stream, text: &ChildLine| {
		seen.borrow_mut().push((stream, text.as_bytes().to_vec()));
	};
	let line = |text: &ChildLine| see(Stream::Stdout, text);
	let stderr_line = |text: &ChildLine| see(Stream::Stderr, text);
	let hook = RunHook {
		line: &line,
		stderr_line: &stderr_line,
		..RunHook::default()
	};
	let mut capture = QuietCapture::new(limit);
	let within = read_list
		.iter()
		.map(|entry| capture.keep(entry.0, entry.1, &hook))
		.collect();
	capture.end(&hook);
	let (stdout, stderr) = capture.into_stdout_and_stderr();
	Kept {
		line_list: seen.take(),
		stderr,
		stdout,
		within,
	}
}

fn out(line: &[u8]) -> (Stream, Vec<u8>) {
	(Stream::Stdout, line.to_vec())
}

fn err(line: &[u8]) -> (Stream, Vec<u8>) {
	(Stream::Stderr, line.to_vec())
}

#[test]
fn bytes_are_kept_as_written() {
	let kept = kept(
		100,
		&[
			(Stream::Stdout, b"a\r\n\n\xff"),
			(Stream::Stderr, b"\rb"),
			(Stream::Stdout, b"\xe2\x82"),
		],
	);
	assert_eq!(kept.stdout, b"a\r\n\n\xff\xe2\x82");
	assert_eq!(kept.stderr, b"\rb");
	assert_eq!(kept.within, [true, true, true]);
}

#[test]
fn line_is_reported_once_complete_whatever_the_read_boundary() {
	let kept = kept(
		100,
		&[
			(Stream::Stdout, b"one\ntw"),
			(Stream::Stderr, b"warn\n"),
			(Stream::Stdout, b"o\n\nthree"),
		],
	);
	assert_eq!(
		kept.line_list,
		[
			out(b"one"),
			err(b"warn"),
			out(b"two"),
			out(b""),
			out(b"three")
		]
	);
}

#[test]
fn stream_end_reports_its_last_line_at_once_and_only_once() {
	let kept = kept(
		100,
		&[
			(Stream::Stdout, b"tail"),
			(Stream::Stdout, b""),
			(Stream::Stderr, b"later\n"),
		],
	);
	assert_eq!(kept.line_list, [out(b"tail"), err(b"later")]);
}

#[test]
fn stream_at_its_limit_is_within_and_1_byte_more_is_not() {
	let exact = kept(4, &[(Stream::Stdout, b"ab\nc")]);
	assert_eq!(exact.within, [true]);
	let passed = kept(
		4,
		&[
			(Stream::Stdout, b"ab\ncd"),
			(Stream::Stdout, b"\ne\n"),
			(Stream::Stderr, b"err"),
		],
	);
	assert_eq!(passed.within, [false, false, true]);
	assert_eq!(passed.stdout, b"ab\nc");
	assert_eq!(passed.stderr, b"err");
	assert_eq!(passed.line_list, [out(b"ab"), err(b"err")]);
}

#[test]
fn limit_of_0_keeps_nothing_and_allows_silence() {
	let silent = kept(0, &[(Stream::Stdout, b"")]);
	assert_eq!(silent.within, [true]);
	let passed = kept(0, &[(Stream::Stdout, b"\n")]);
	assert_eq!(passed.within, [false]);
	assert_eq!(passed.stdout, b"");
	assert_eq!(passed.line_list, []);
}

#[test]
fn greatest_limit_never_passes() {
	assert_eq!(kept(u64::MAX, &[(Stream::Stdout, b"a")]).within, [true]);
}
