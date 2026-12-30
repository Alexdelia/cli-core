use std::ffi::OsString;
use std::fs::read_to_string;
use std::io;
use std::time::Duration;

use app::test_support::sandbox::Sandbox;
use app::{Context, Exit, run, unaugmented};
use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;
use proc::{Interrupt, Runner};
use ui::test_support::captured_on::captured_on;
use ui::test_support::recorded::event_list;
use ui::{ChildExit, Event, OutputOption, TaskOutcome, Terminal};

use crate::test_support::exec_cli::{ExecCli, dispatch};
use crate::test_support::spawn_failure::not_found;
use crate::{ExecTarget, exec};

const SCRIPT: &str = "echo out; echo err >&2; exit 3";

type Dispatch = fn(ExecCli, &[OsString], OutputOption, Context<'_>) -> Exit;

struct Outcome {
	err: String,
	exit: Exit,
	out: String,
}

fn failing_child() -> ScriptedChild {
	ScriptedChild::default()
		.chunk(Duration::ZERO, ui::Stream::Stdout, &["out"])
		.chunk(Duration::ZERO, ui::Stream::Stderr, &["err"])
		.exit(Duration::ZERO, Some(ChildExit::Code(3)))
}

fn run_exec(sandbox: &Sandbox, runner: &dyn Runner, word_list: &[&str]) -> Outcome {
	let mut captured = captured_on(Terminal::default());
	let context = Context {
		runner,
		..sandbox.context(&mut captured.stdio)
	};
	let argument_list: Vec<OsString> = word_list.iter().map(OsString::from).collect();
	let dispatch: Dispatch = dispatch;
	let exit = run::<ExecCli, Dispatch>(&argument_list, context, unaugmented, dispatch);
	Outcome {
		err: captured.err.text().unwrap(),
		exit,
		out: captured.out.text().unwrap(),
	}
}

fn run_failing(word_list: &[&str]) -> (Outcome, Sandbox) {
	let sandbox = Sandbox::new().unwrap();
	let runner = ScriptedRunner::default().child(&["bash", "-c", SCRIPT], failing_child());
	let outcome = run_exec(&sandbox, &runner, word_list);
	(outcome, sandbox)
}

#[test]
fn failing_child_exits_with_its_code_and_shows_its_output() {
	let (outcome, _sandbox) = run_failing(&["demo", "exec", "--", "bash", "-c", SCRIPT]);
	assert_eq!(outcome.exit, Exit::Code(3));
	let line_list: Vec<&str> = outcome.out.lines().collect();
	assert_eq!(
		line_list[1..3],
		["bash | out", "bash | err"],
		"{}",
		outcome.out
	);
	assert!(line_list[4].starts_with("KO bash -c "), "{}", outcome.out);
}

#[test]
fn run_log_carries_what_the_terminal_showed() {
	let (outcome, sandbox) = run_failing(&["demo", "exec", "--", "bash", "-c", SCRIPT]);
	let run_log = read_to_string(sandbox.latest_run().join("run.log")).unwrap();
	assert_eq!(outcome.err, "");
	assert_eq!(outcome.out, run_log);
}

#[test]
fn label_flag_names_the_task() {
	let (outcome, _sandbox) = run_failing(&[
		"demo", "exec", "--label", "probe", "--", "bash", "-c", SCRIPT,
	]);
	assert_eq!(outcome.exit, Exit::Code(3));
	let line_list: Vec<&str> = outcome.out.lines().collect();
	assert_eq!(
		line_list[0], "probe $ bash -c 'echo out; echo err >&2; exit 3'",
		"{}",
		outcome.out
	);
	assert!(
		line_list[4].starts_with("KO probe bash -c 'echo out; echo err >&2; exit 3' "),
		"{}",
		outcome.out
	);
}

#[test]
fn passing_child_ends_passed() {
	let sandbox = Sandbox::new().unwrap();
	let child = ScriptedChild::default().exit(Duration::ZERO, Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["true"], child);
	let ran = run_exec(&sandbox, &runner, &["demo", "exec", "--", "true"]);
	assert_eq!(ran.exit, Exit::Ok);
	let summary_list: Vec<TaskOutcome> = event_list(&sandbox.latest_run())
		.unwrap()
		.into_iter()
		.filter_map(|event| {
			if let Event::Summary {
				cached: None,
				failed: None,
				duration_ms: _duration_ms,
				outcome: summary,
				passed: _passed,
				skipped: None,
				total: _total,
				waiting: _waiting,
			} = event
			{
				Some(summary)
			} else {
				None
			}
		})
		.collect();
	assert_eq!(summary_list, [TaskOutcome::Passed]);
	assert!(ran.out.contains("OK 1|0/1 "), "{}", ran.out);
}

#[test]
fn unspawnable_program_exits_127() {
	let sandbox = Sandbox::new().unwrap();
	let runner = ScriptedRunner::default().failure(&["nope"], not_found());
	let outcome = run_exec(&sandbox, &runner, &["demo", "exec", "--", "nope"]);
	assert_eq!(outcome.exit, Exit::Code(127));
	assert!(outcome.out.starts_with("KO nope "), "{}", outcome.out);
}

#[test]
fn unrecorded_program_is_data_error() {
	let sandbox = Sandbox::new().unwrap();
	let outcome = run_exec(&sandbox, &sandbox.runner, &["demo", "exec", "--", "git"]);
	assert_eq!(outcome.exit, Exit::DataError);
	assert!(outcome.out.starts_with("KO git "), "{}", outcome.out);
	assert_eq!(outcome.err, "error: no recorded run of git\n");
}

#[test]
fn interrupted_child_exits_130() {
	let sandbox = Sandbox::new()
		.unwrap()
		.interrupted(vec![(Duration::from_millis(50), Interrupt::Interrupt)]);
	let child = ScriptedChild::default().exit(Duration::from_secs(1), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["sleep", "1"], child);
	let outcome = run_exec(&sandbox, &runner, &["demo", "exec", "--", "sleep", "1"]);
	assert_eq!(outcome.exit, Exit::Code(130));
	let finished: Vec<(Option<ChildExit>, u64)> = event_list(&sandbox.latest_run())
		.unwrap()
		.into_iter()
		.filter_map(|event| {
			if let Event::TaskFinished {
				duration_ms,
				exit,
				outcome: _outcome,
			} = event
			{
				Some((exit, duration_ms))
			} else {
				None
			}
		})
		.collect();
	assert_eq!(finished, [(Some(ChildExit::Signal(2)), 50)]);
	let event_text = read_to_string(sandbox.latest_run().join("events.jsonl")).unwrap();
	let last = event_text.lines().next_back().unwrap();
	assert!(last.contains(",\"event\":{\"summary\":"), "{event_text}");
}

#[test]
fn unreadable_current_directory_is_os_error() {
	let mut sandbox = Sandbox::new().unwrap();
	sandbox.env.cwd = Err(io::Error::from(io::ErrorKind::NotFound));
	let outcome = run_exec(
		&sandbox,
		&ScriptedRunner::default(),
		&["demo", "exec", "--", "true"],
	);
	assert_eq!(outcome.exit, Exit::OsError);
	assert_eq!(outcome.out, "");
	assert_eq!(outcome.err.lines().count(), 1, "{}", outcome.err);
	assert!(
		outcome.err.contains("cannot read the current directory: "),
		"{}",
		outcome.err
	);
	assert!(!sandbox.app_root().exists());
}

#[test]
fn empty_command_is_usage_error() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let target = ExecTarget {
		command: Vec::new(),
		label: None,
	};
	let exit = exec(
		&target,
		&[],
		OutputOption::default(),
		sandbox.context(&mut captured.stdio),
	);
	assert_eq!(exit, Exit::Usage);
	assert_eq!(captured.err.text().unwrap(), "error: no command to run\n");
	assert!(!sandbox.app_root().exists());
}
