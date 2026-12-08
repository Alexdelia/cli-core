use std::time::Duration;

use app::test_support::paused_runtime::paused_runtime;
use app::{Exit, Refusal};
use clock::SystemClock;
use proc::Program;
use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;
use ui::test_support::captured::captured;
use ui::test_support::preset_mode::PLAIN;
use ui::{ChildExit, Stream};

use crate::bare_run::{BareEnd, bare_run};
use crate::refusal::{failed_run, spawn_refused};
use crate::test_support::spawn_failure::not_found;

fn ended(child: ScriptedChild) -> BareEnd {
	let runner = ScriptedRunner::default().child(&["tool", "build"], child);
	let clock = SystemClock::start();
	paused_runtime()
		.unwrap()
		.block_on(bare_run(&runner, &program(), &clock))
		.ok()
		.unwrap()
}

fn program() -> Program {
	Program::new("tool", "/").arg("build")
}

fn reported(refusal: &Refusal) -> String {
	let mut live = captured(None);
	let _exit = refusal.reported(&mut live.stdio, PLAIN);
	live.err.text().unwrap()
}

#[test]
fn spawn_refused_names_the_command_and_exits_not_found() {
	let refusal = spawn_refused(&program(), &not_found());
	assert_eq!(refusal.exit(), Exit::Code(127));
	let text = reported(&refusal);
	assert!(text.starts_with("error: cannot run tool build"), "{text:?}");
}

#[test]
fn failed_run_shows_the_stderr_tail_as_help() {
	let child = ScriptedChild::default()
		.chunk(Duration::ZERO, Stream::Stderr, &["boom", "bang"])
		.exit(Duration::ZERO, Some(ChildExit::Code(2)));
	let refusal = failed_run(&program(), &ended(child));
	assert_eq!(refusal.exit(), Exit::Code(2));
	let text = reported(&refusal);
	assert!(text.starts_with("error: tool build failed\n"), "{text:?}");
	assert!(text.contains("boom"), "{text:?}");
	assert!(text.contains("bang"), "{text:?}");
}

#[test]
fn failed_run_without_stderr_has_no_help() {
	let child = ScriptedChild::default().exit(Duration::ZERO, Some(ChildExit::Code(1)));
	let refusal = failed_run(&program(), &ended(child));
	assert_eq!(refusal.exit(), Exit::Code(1));
	assert!(refusal.notice().help.is_none());
}

#[test]
fn failed_run_of_a_killed_child_exits_with_its_signal_code() {
	let child = ScriptedChild::default().exit(Duration::ZERO, Some(ChildExit::Signal(9)));
	let refusal = failed_run(&program(), &ended(child));
	assert_eq!(refusal.exit(), Exit::Code(137));
}

#[test]
fn failed_run_without_exit_is_unavailable() {
	let refusal = failed_run(&program(), &ended(ScriptedChild::default()));
	assert_eq!(refusal.exit(), Exit::Unavailable);
}
