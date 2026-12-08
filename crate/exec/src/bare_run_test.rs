use std::time::Duration;

use app::test_support::paused_runtime::paused_runtime;
use clock::SystemClock;
use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;
use proc::{Program, SpawnErrorKind};
use ui::{ChildExit, Stream};

use crate::bare_run::{BareEnd, bare_run};
use crate::test_support::spawn_failure::not_found;

fn ended(child: ScriptedChild) -> BareEnd {
	let runner = ScriptedRunner::default().child(&["tool"], child);
	let clock = SystemClock::start();
	paused_runtime()
		.unwrap()
		.block_on(bare_run(&runner, &Program::new("tool", "/"), &clock))
		.ok()
		.unwrap()
}

#[test]
fn bare_run_keeps_stdout_and_the_stderr_tail() {
	let child = ScriptedChild::default()
		.chunk(Duration::ZERO, Stream::Stderr, &["a", "b", "c", "d"])
		.chunk(Duration::ZERO, Stream::Stdout, &["one", "two"])
		.exit(Duration::ZERO, Some(ChildExit::Code(0)));
	let end = ended(child);
	assert!(end.passed());
	assert_eq!(end.stdout, "one\ntwo\n");
	assert_eq!(end.stderr_tail, ["b", "c", "d"]);
}

#[test]
fn bare_run_skips_a_read_failure() {
	let child = ScriptedChild::default()
		.read_failure(Duration::ZERO, Stream::Stderr, "gone")
		.exit(Duration::ZERO, Some(ChildExit::Code(0)));
	let end = ended(child);
	assert!(end.passed());
	assert_eq!(end.stderr_tail, Vec::<String>::new());
}

#[test]
fn bare_run_without_exit_has_none() {
	let end = ended(ScriptedChild::default());
	assert!(!end.passed());
	assert_eq!(end.exit, None);
}

#[test]
fn bare_run_spawn_failure_is_returned() {
	let runner = ScriptedRunner::default().failure(&["tool"], not_found());
	let clock = SystemClock::start();
	let ran =
		paused_runtime()
			.unwrap()
			.block_on(bare_run(&runner, &Program::new("tool", "/"), &clock));
	let error = ran.unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::NotFound);
}
