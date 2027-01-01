use std::cell::RefCell;
use std::fs;

use proc::{BoundedRun, End, Program, RunBound, RunHook, RunStop};
use ui::{ChildExit, ChildLine, TaskOutcome, label};

use crate::child_line::{WELL_UNDER_GRACE, line};
use crate::process_exit::{TOKEN_NAME, token_survivor_list};
use crate::real_session::{
	PIPE_PROBE, RealRun, bash, output_list, partial_list, real_session,
	real_session_on_paused_time, real_terminal_session,
};

const ROOMY: u64 = 1 << 24;
const MEBIBYTE: usize = 1024 * 1024;

fn quiet_run(program: Program) -> RealRun<BoundedRun> {
	real_session(async |session| {
		session
			.run_bounded(label!("tool"), None, program, RunBound::default())
			.await
			.unwrap()
	})
}

#[test]
fn quiet_run_returns_the_exact_bytes_of_each_stream() {
	let run = quiet_run(
		bash("printf 'a\\r\\n\\n\\xffb\\xe2\\x82'; printf '\\rwarn' >&2; exit 3")
			.capture_quiet(ROOMY),
	);
	assert_eq!(run.value.finished.stdout, b"a\r\n\n\xffb\xe2\x82");
	assert_eq!(run.value.finished.stderr, b"\rwarn");
	assert_eq!(
		run.value.finished.end,
		End::Exited(Some(ChildExit::Code(3)))
	);
	assert_eq!(run.value.stop, None);
	assert_eq!(output_list(&run.record_list), []);
	assert_eq!(partial_list(&run.record_list), []);
	assert!(!run.run_dir.join("tool.log").exists());
	let event_text = fs::read_to_string(run.run_dir.join("events.jsonl")).unwrap();
	assert_eq!(event_text.matches("task_started").count(), 1);
	assert_eq!(event_text.matches("task_finished").count(), 1);
}

#[test]
fn quiet_child_of_a_terminal_session_gets_pipe_set_and_no_pager() {
	let run = real_terminal_session(None, async |session| {
		let program = bash(PIPE_PROBE).capture_quiet(ROOMY);
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.stdout, b"pipe\nunpaged\n");
}

#[test]
fn quiet_child_echoing_more_than_a_pipe_buffer_does_not_deadlock() {
	let content: Vec<u8> = (0..=u8::MAX).cycle().take(MEBIBYTE).collect();
	let run = quiet_run(
		Program::new("cat", "/")
			.stdin_bytes(content.clone())
			.capture_quiet(ROOMY),
	);
	assert!(run.value.finished.stdout == content);
}

#[test]
fn line_of_a_stream_closed_early_is_reported_before_the_run_ends() {
	let run = real_session(async |session| {
		let seen = RefCell::new(Vec::new());
		let see = |line: &ChildLine| seen.borrow_mut().push(line.clone());
		let hook = RunHook {
			line: &see,
			stderr_line: &see,
			..RunHook::default()
		};
		let tmp = tempfile::tempdir().unwrap();
		let closed = tmp.path().join("closed");
		let spawned_see = |line: &ChildLine| {
			see(line);
			fs::write(&closed, "").unwrap();
		};
		let program = bash(&format!(
			"printf tail; exec >&-; until [ -e '{path}' ] || ((SECONDS >= 30)); do sleep 0.01; done; [ -e '{path}' ] && echo after >&2",
			path = closed.display()
		))
		.capture_quiet(ROOMY);
		let closing = RunHook {
			line: &spawned_see,
			..hook
		};
		let _finished = session
			.run_hooked(label!("bash"), None, program, closing)
			.await
			.unwrap();
		seen.take()
	});
	assert_eq!(run.value, [line("tail"), line("after")]);
}

#[test]
fn child_that_closed_both_streams_is_waited_for() {
	let run = quiet_run(bash("printf a; exec >&- 2>&-; sleep 0.05; exit 4").capture_quiet(ROOMY));
	assert_eq!(run.value.finished.stdout, b"a");
	assert_eq!(
		run.value.finished.end,
		End::Exited(Some(ChildExit::Code(4)))
	);
}

#[test]
fn endless_output_is_stopped_at_its_limit() {
	let run = quiet_run(Program::new("yes", "/").capture_quiet(5));
	assert_eq!(run.value.stop, Some(RunStop::OutputLimit));
	assert_eq!(run.value.finished.outcome, TaskOutcome::Failed);
	assert_eq!(run.value.finished.stdout, b"y\ny\ny");
	assert_eq!(
		run.value.finished.end,
		End::Exited(Some(ChildExit::Signal(15)))
	);
	assert!(run.elapsed < WELL_UNDER_GRACE);
}

#[test]
fn child_exiting_right_past_its_limit_is_always_failed() {
	for _ in 0_u8..20 {
		let run = quiet_run(bash("printf abcdef").capture_quiet(5));
		assert_eq!(run.value.stop, Some(RunStop::OutputLimit));
		assert_eq!(run.value.finished.outcome, TaskOutcome::Failed);
		assert_eq!(run.value.finished.stdout, b"abcde");
	}
	let exact = quiet_run(bash("printf abcde").capture_quiet(5));
	assert_eq!(exact.value.stop, None);
	assert_eq!(exact.value.finished.outcome, TaskOutcome::Passed);
}

#[test]
fn flood_ignoring_terminate_is_killed_with_its_daemon() {
	let tmp = tempfile::tempdir().unwrap();
	let token = tmp.path().display().to_string();
	let run = real_session_on_paused_time(async |session| {
		let program = bash("trap '' TERM; setsid sleep 100 & yes")
			.env(TOKEN_NAME, &token)
			.capture_quiet(MEBIBYTE.try_into().unwrap());
		session
			.run_bounded(label!("bash"), None, program, RunBound::default())
			.await
			.unwrap()
	});
	assert_eq!(run.value.stop, Some(RunStop::OutputLimit));
	assert_eq!(run.value.finished.stdout.len(), MEBIBYTE);
	assert_eq!(
		run.value.finished.end,
		End::Exited(Some(ChildExit::Signal(9)))
	);
	assert_eq!(token_survivor_list(&token), Vec::<i32>::new());
}
