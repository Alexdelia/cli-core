use std::cell::RefCell;

use ui::{ChildExit, ChildLine, Stream, TaskOutcome, label};

use super::{End, RunHook};
use crate::redaction::Redaction;
use crate::replay::Replay;
use crate::test_support::debug_record::debug_message_list;
use crate::test_support::event_file::write_event_file;
use crate::test_support::event_kind::{is_task_output, is_task_partial};
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::paused_session;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::session_script::{finished_list, program};

const LIMIT: u64 = 1024;

fn writing() -> ScriptedChild {
	ScriptedChild::default()
		.bytes(millisecond(0), Stream::Stdout, b"one\ntw")
		.bytes(millisecond(10), Stream::Stderr, b"\xff\r\n")
		.bytes(millisecond(20), Stream::Stdout, b"o")
		.exit(millisecond(30), Some(ChildExit::Code(0)))
}

#[test]
fn quiet_run_returns_exact_bytes_and_journals_no_output() {
	let runner = ScriptedRunner::default().child(&["tool"], writing());
	let run = paused_session(&runner, async |session| {
		let finished = session
			.run(label!("tool"), None, program("tool").capture_quiet(LIMIT))
			.await
			.unwrap();
		let log_path = session.log_path(finished.id).await;
		(finished, log_path)
	});
	let (finished, log_path) = run.end.value;
	assert_eq!(finished.stdout, b"one\ntwo");
	assert_eq!(finished.stderr, b"\xff\r\n");
	assert_eq!(finished.outcome, TaskOutcome::Passed);
	assert_eq!(log_path, None);
	assert!(
		!run.record_list
			.iter()
			.any(|record| is_task_output(&record.event) || is_task_partial(&record.event))
	);
	assert_eq!(finished_list(&run.record_list).len(), 1);
}

#[test]
fn quiet_run_reports_each_line_to_its_hook() {
	let runner = ScriptedRunner::default().child(&["tool"], writing());
	let run = paused_session(&runner, async |session| {
		let seen = RefCell::new(Vec::new());
		let line = |line: &ChildLine| {
			seen.borrow_mut()
				.push((session.clock().elapsed(), line.clone()));
		};
		let hook = RunHook {
			line: &line,
			stderr_line: &line,
			..RunHook::default()
		};
		let quiet = program("tool").capture_quiet(LIMIT);
		let _finished = session
			.run_hooked(label!("tool"), None, quiet, hook)
			.await
			.unwrap();
		seen.take()
	});
	assert_eq!(
		run.end.value,
		[
			(millisecond(0), ChildLine::new("one")),
			(millisecond(10), ChildLine::new(b"\xff\r".as_slice())),
			(millisecond(30), ChildLine::new("two")),
		]
	);
}

#[test]
fn line_of_a_runner_without_bytes_is_kept_terminated() {
	let script = ScriptedChild::default()
		.chunk_with_partial(millisecond(0), Stream::Stdout, &["a", "b"], "1/8")
		.exit(millisecond(10), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["tool"], script);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("tool"), None, program("tool").capture_quiet(LIMIT))
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.stdout, b"a\nb\n");
	assert_eq!(run.end.value.stderr, b"");
}

#[test]
fn bytes_of_a_program_that_is_not_quiet_are_ignored() {
	let runner = ScriptedRunner::default().child(&["tool"], writing());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("tool"), None, program("tool").capture_stdout())
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.stdout, b"");
	assert_eq!(run.end.value.outcome, TaskOutcome::Passed);
}

#[test]
fn replay_answers_a_quiet_run_with_its_exit_and_no_output() {
	let run_quiet = async |session: &super::Session<'_>| {
		session
			.run(label!("tool"), None, program("tool").capture_quiet(LIMIT))
			.await
			.unwrap()
	};
	let script = ScriptedChild::default()
		.bytes(millisecond(0), Stream::Stdout, b"found\n")
		.exit(millisecond(20), Some(ChildExit::Code(3)));
	let runner = ScriptedRunner::default().child(&["tool"], script);
	let live = paused_session(&runner, run_quiet);
	let tmp = tempfile::tempdir().unwrap();
	let event_file = write_event_file(tmp.path(), &live.event_text);
	let replay = Replay::from_event_file(&event_file, Redaction::new(None, None)).unwrap();
	let replayed = paused_session(&replay, run_quiet);
	assert_eq!(replayed.end.value.stdout, b"");
	assert_eq!(
		replayed.end.value.end,
		End::Exited(Some(ChildExit::Code(3)))
	);
	assert_eq!(replayed.record_list, live.record_list);
}

#[test]
fn quiet_run_whose_read_failed_keeps_what_was_read() {
	let script = ScriptedChild::default()
		.bytes(millisecond(0), Stream::Stdout, b"part")
		.read_failure(millisecond(10), Stream::Stdout, "read broke")
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["tool"], script);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("tool"), None, program("tool").capture_quiet(LIMIT))
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.stdout, b"part");
	assert_eq!(
		debug_message_list(&run.record_list),
		["cannot read Stdout: read broke"]
	);
	assert_eq!(run.end.value.outcome, TaskOutcome::Passed);
}
