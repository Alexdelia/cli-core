use std::fs;

use proc::Program;
use ui::{TaskOutcome, label};

use crate::real_session::{bash, real_session, real_session_on_own_stdio, real_terminal_session};

const MEBIBYTE: usize = 1024 * 1024;
const LINE: &[u8] = b"0123456789abcde\n";

fn mebibyte() -> Vec<u8> {
	LINE.repeat(MEBIBYTE.div_euclid(LINE.len()))
}

fn cat() -> Program {
	Program::new("cat", "/")
		.stdin_bytes(mebibyte())
		.capture_stdout_hidden()
}

#[test]
fn child_echoing_a_mebibyte_does_not_deadlock() {
	let run = real_session(async |session| session.run(label!("cat"), None, cat()).await.unwrap());
	assert_eq!(run.value.outcome, TaskOutcome::Passed);
	assert!(run.value.stdout == mebibyte());
}

#[test]
fn child_of_a_terminal_session_reads_the_same_bytes() {
	let run = real_terminal_session(None, async |session| {
		session.run(label!("cat"), None, cat()).await.unwrap()
	});
	assert_eq!(run.value.outcome, TaskOutcome::Passed);
	assert!(run.value.stdout == mebibyte());
}

#[test]
fn child_reads_exactly_the_bytes_then_the_end() {
	let run = real_session(async |session| {
		let program = bash("cat; echo '|'").stdin_bytes("a\n\nb").capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.stdout, b"a\n\nb|\n");
}

#[test]
fn child_leaving_its_stdin_unread_passes() {
	let run = real_session(async |session| {
		let program = bash("exec <&-; exit 0").stdin_bytes(mebibyte());
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.outcome, TaskOutcome::Passed);
}

#[test]
fn stdin_bytes_stay_out_of_the_event_file() {
	let run = real_session(async |session| {
		let program = bash("cat >/dev/null").stdin_bytes("hunter2");
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.outcome, TaskOutcome::Passed);
	let event_text = fs::read_to_string(run.run_dir.join("events.jsonl")).unwrap();
	assert!(!event_text.contains("hunter2"));
}

#[test]
fn attached_child_reads_the_bytes() {
	let tmp = tempfile::tempdir().unwrap();
	let copy = tmp.path().join("copy");
	let _run = real_session_on_own_stdio(async |session| {
		let program = bash(&format!("cat >'{path}'", path = copy.display()))
			.attached()
			.stdin_bytes("attached");
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(fs::read(&copy).unwrap(), b"attached");
}
