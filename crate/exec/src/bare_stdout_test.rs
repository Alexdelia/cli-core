use std::time::Duration;

use app::test_support::paused_runtime::paused_runtime;
use app::{Exit, Refusal};
use clock::SystemClock;
use proc::Program;
use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;
use ui::{ChildExit, Stream};

use crate::bare_stdout::bare_stdout;
use crate::test_support::spawn_failure::not_found;

fn blocked<Output, Run>(future: Run) -> Output
where
	Run: Future<Output = Output>,
{
	paused_runtime().unwrap().block_on(future)
}

fn run_tool(runner: &ScriptedRunner) -> Result<String, Refusal> {
	let clock = SystemClock::start();
	blocked(bare_stdout(runner, &Program::new("tool", "/"), &clock))
}

#[test]
fn passing_tool_gives_its_stdout() {
	let child = ScriptedChild::default()
		.chunk(Duration::ZERO, Stream::Stdout, &["one", "two"])
		.exit(Duration::ZERO, Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["tool"], child);
	assert_eq!(run_tool(&runner).unwrap(), "one\ntwo\n");
}

#[test]
fn failing_tool_is_refused_with_its_exit() {
	let child = ScriptedChild::default()
		.chunk(Duration::ZERO, Stream::Stderr, &["boom"])
		.exit(Duration::ZERO, Some(ChildExit::Code(3)));
	let runner = ScriptedRunner::default().child(&["tool"], child);
	let refusal = run_tool(&runner).unwrap_err();
	assert_eq!(refusal.exit(), Exit::Code(3));
}

#[test]
fn unspawnable_tool_is_refused_as_not_found() {
	let runner = ScriptedRunner::default().failure(&["tool"], not_found());
	let refusal = run_tool(&runner).unwrap_err();
	assert_eq!(refusal.exit(), Exit::Code(127));
}
