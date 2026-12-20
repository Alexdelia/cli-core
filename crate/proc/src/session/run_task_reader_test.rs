use super::run_hook::RunHook;
use crate::test_support::argv_program::program;
use crate::test_support::debug_record::debug_list;
use crate::test_support::event_kind::is_task_output;
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::{paused_session, paused_session_held_within};
use crate::test_support::run_task_script::{BUDGET_LIMIT, QUEUED_LINE, at_list};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use clock::{Clock as _, SystemClock};
use std::cell::RefCell;
use std::time::Duration;
use ui::test_support::run_input::at;
use ui::{ChildExit, ChildLine, Stream, TaskOutcome, label};

const QUEUED_CHUNK_COUNT: usize = 5;

#[test]
fn read_failure_is_a_debug_record() {
	let script = ScriptedChild::default()
		.read_failure(millisecond(10), Stream::Stderr, "pipe broke")
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["build"], script);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, program(&["build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		debug_list(&run.record_list),
		[(
			"proc::session::drive".to_owned(),
			"cannot read Stderr: pipe broke".to_owned()
		)]
	);
}

#[test]
fn reader_stops_reading_at_the_limit() {
	let script = (0..QUEUED_CHUNK_COUNT)
		.fold(ScriptedChild::default(), |script, _| {
			script.chunk(millisecond(0), Stream::Stdout, &[QUEUED_LINE])
		})
		.exit(millisecond(0), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["build"], script.clone());
	let held = paused_session_held_within(&runner, Vec::new(), BUDGET_LIMIT, async |session| {
		let timer = SystemClock::at(at(0));
		tokio::join!(
			session.run(label!("build"), None, program(&["build"])),
			async {
				timer.sleep(Duration::from_mins(1)).await;
				script.poll_count()
			}
		)
	});
	let (finished, polled_while_held) = held.run.end.value;
	assert_eq!(polled_while_held, 2);
	assert_eq!(finished.unwrap().outcome, TaskOutcome::Passed);
	assert_eq!(
		at_list(&held.run.record_list, is_task_output).len(),
		QUEUED_CHUNK_COUNT
	);
}

fn hooked_line_list(script: ScriptedChild) -> Vec<ChildLine> {
	let runner = ScriptedRunner::default().child(&["flutter", "run"], script);
	let seen = RefCell::new(Vec::new());
	let line = |line: &ChildLine| seen.borrow_mut().push(line.clone());
	let hook = RunHook {
		line: &line,
		..RunHook::default()
	};
	let _run = paused_session(&runner, async |session| {
		session
			.run_hooked(label!("flutter"), None, program(&["flutter", "run"]), hook)
			.await
			.unwrap()
	});
	seen.into_inner()
}

#[test]
fn hook_sees_each_complete_line() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.chunk(millisecond(10), Stream::Stdout, &["b"])
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	assert_eq!(
		hooked_line_list(script),
		[ChildLine::new("a"), ChildLine::new("b")]
	);
}

#[test]
fn stderr_lines_reach_only_the_stderr_hook() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["out"])
		.chunk(millisecond(10), Stream::Stderr, &["err"])
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["flutter", "run"], script);
	let out_seen = RefCell::new(Vec::new());
	let err_seen = RefCell::new(Vec::new());
	let stdout_seen = |line: &ChildLine| out_seen.borrow_mut().push(line.clone());
	let stderr_seen = |line: &ChildLine| err_seen.borrow_mut().push(line.clone());
	let hook = RunHook {
		line: &stdout_seen,
		stderr_line: &stderr_seen,
		..RunHook::default()
	};
	let _run = paused_session(&runner, async |session| {
		session
			.run_hooked(label!("flutter"), None, program(&["flutter", "run"]), hook)
			.await
			.unwrap()
	});
	assert_eq!(out_seen.into_inner(), [ChildLine::new("out")]);
	assert_eq!(err_seen.into_inner(), [ChildLine::new("err")]);
}

#[test]
fn hook_skips_partial_line() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.partial(millisecond(10), Stream::Stdout, "c")
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	assert_eq!(hooked_line_list(script), [ChildLine::new("a")]);
}

#[test]
fn hook_skips_stderr_line() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stderr, &["e"])
		.chunk(millisecond(10), Stream::Stdout, &["a"])
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	assert_eq!(hooked_line_list(script), [ChildLine::new("a")]);
}
