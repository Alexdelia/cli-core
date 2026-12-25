use std::time::Duration;

use app::test_support::sandbox::Sandbox;
use app::{Exit, RunSetting};
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::captured::{Captured, closed_stdout, failing};
use ui::test_support::captured_on::captured_on;
use ui::test_support::preset_mode::PLAIN;
use ui::test_support::run_input::START;
use ui::{EventLog, Notice, OutputOption, RunHeaderInput, Stdio, Terminal, label, prose};

use crate::test_support::recorded_run::{FINISHED, UNFINISHED, recorded};
use crate::test_support::scoped_app::{FIRST, inside, scoped};
use crate::{RunChoice, RunSelector, list_run};

const OLD: &str = "2026-10-23T15:30:01+02:00_hello_1";
const MIDDLE: &str = "2026-10-23T15:30:02+02:00_exec_1";
const NEW: &str = "2026-10-23T15:30:03+02:00_hello_1";

fn selector(run: Option<RunChoice>, any_scope: bool) -> RunSelector {
	RunSelector {
		any_scope,
		debug: false,
		limit: 20,
		list: true,
		#[cfg(feature = "report")]
		report: crate::ReportSelector::default(),
		run,
	}
}

fn list_on(sandbox: &Sandbox, selector: &RunSelector, stdio: &mut Stdio) -> Exit {
	list_run(selector, OutputOption::default(), sandbox.context(stdio))
}

fn listed_in(sandbox: &Sandbox, selector: &RunSelector) -> (Exit, Captured) {
	let mut captured = captured_on(Terminal::default());
	let exit = list_on(sandbox, selector, &mut captured.stdio);
	(exit, captured)
}

fn listed(sandbox: &Sandbox, selector: &RunSelector) -> Vec<String> {
	let (exit, captured) = listed_in(sandbox, selector);
	assert_eq!(exit, Exit::Ok);
	captured
		.out
		.text()
		.unwrap()
		.lines()
		.map(str::to_owned)
		.collect()
}

fn sandbox_with_run_triple() -> Sandbox {
	let sandbox = Sandbox::new().unwrap();
	recorded(&sandbox, OLD, label!("hello"), None, FINISHED).unwrap();
	recorded(&sandbox, MIDDLE, label!("exec"), None, UNFINISHED).unwrap();
	recorded(&sandbox, NEW, label!("hello"), None, FINISHED).unwrap();
	sandbox
}

#[test]
fn list_shows_every_process_newest_first() {
	assert_eq!(
		listed(&sandbox_with_run_triple(), &selector(None, false)),
		[
			format!("OK {NEW} 250ms"),
			format!("KO {MIDDLE}"),
			format!("OK {OLD} 250ms"),
		]
	);
}

#[test]
fn list_honors_tool() {
	let exec = selector(Some(RunChoice::Process(label!("exec"))), false);
	assert_eq!(
		listed(&sandbox_with_run_triple(), &exec),
		[format!("KO {MIDDLE}")]
	);
}

#[test]
fn list_shows_a_live_run_as_running() {
	let sandbox = Sandbox::new().unwrap();
	let mut live = captured_on(Terminal::default());
	let header = RunHeaderInput {
		argv: Vec::new(),
		cwd: "/".to_owned(),
		pid: 1,
		process: label!("exec"),
		#[cfg(feature = "report")]
		report_mode: false,
		scope: None,
		version: "0".to_owned(),
	};
	let log = EventLog::open(
		&mut live.stdio,
		&sandbox.log_root(),
		header,
		PLAIN,
		START,
		DEFAULT_RETENTION,
	)
	.unwrap();
	let name = log
		.run_dir()
		.file_name()
		.unwrap()
		.to_str()
		.unwrap()
		.to_owned();
	assert_eq!(
		listed(&sandbox, &selector(None, false)),
		[format!("RUN {name}")]
	);
	let _outcome = log.finish(START, Duration::ZERO).unwrap();
	assert_eq!(
		listed(&sandbox, &selector(None, false)),
		[format!("OK {name} 0ms")]
	);
}

#[test]
fn list_honors_limit() {
	let limited = RunSelector {
		limit: 2,
		..selector(None, false)
	};
	assert_eq!(listed(&sandbox_with_run_triple(), &limited).len(), 2);
}

#[test]
fn list_scopes_to_the_scope_unless_any_scope() {
	let scoped_outside = scoped(Sandbox::new().unwrap(), RunSetting::DEFAULT);
	recorded(&scoped_outside, OLD, label!("hello"), None, FINISHED).unwrap();
	recorded(
		&scoped_outside,
		MIDDLE,
		label!("exec"),
		Some(FIRST),
		FINISHED,
	)
	.unwrap();
	assert_eq!(
		listed(&scoped_outside, &selector(None, false)),
		[format!("OK {OLD} 250ms")]
	);
	let scoped_inside = scoped_outside.with_run_setting(inside(FIRST));
	assert_eq!(
		listed(&scoped_inside, &selector(None, false)),
		[format!("OK {MIDDLE} scope 250ms")]
	);
	assert_eq!(listed(&scoped_inside, &selector(None, true)).len(), 2);
}

#[test]
fn list_with_a_broken_config_warns_and_lists_every_scope() {
	let broken = RunSetting {
		warning: Some(Notice::from(prose!("unknown key run.agee"))),
		..RunSetting::DEFAULT
	};
	let sandbox = scoped(Sandbox::new().unwrap(), broken);
	recorded(&sandbox, OLD, label!("hello"), None, FINISHED).unwrap();
	recorded(&sandbox, MIDDLE, label!("exec"), Some(FIRST), FINISHED).unwrap();
	let (exit, captured) = listed_in(&sandbox, &selector(None, false));
	assert_eq!(exit, Exit::Ok);
	assert_eq!(captured.out.text().unwrap().lines().count(), 2);
	assert_eq!(
		captured.err.text().unwrap(),
		"warning: unknown key run.agee\n"
	);
}

#[test]
fn list_with_run_is_usage_error() {
	let sandbox = sandbox_with_run_triple();
	for run in ["latest", "2026"] {
		let (exit, captured) = listed_in(
			&sandbox,
			&selector(Some(RunChoice::Run(run.to_owned())), false),
		);
		assert_eq!(exit, Exit::Usage, "{run}");
		assert_eq!(
			captured.err.text().unwrap(),
			format!("error: --list takes a tool name, not run {run}\n")
		);
		assert_eq!(captured.out.text().unwrap(), "");
	}
}

#[test]
fn list_with_run_refuses_before_reading_the_run_setting() {
	let broken = RunSetting {
		warning: Some(Notice::from(prose!("unknown key run.agee"))),
		..RunSetting::DEFAULT
	};
	let sandbox = scoped(sandbox_with_run_triple(), broken);
	let (exit, captured) = listed_in(
		&sandbox,
		&selector(Some(RunChoice::Run("latest".to_owned())), false),
	);
	assert_eq!(exit, Exit::Usage);
	assert_eq!(
		captured.err.text().unwrap(),
		"error: --list takes a tool name, not run latest\n"
	);
}

#[test]
fn list_without_any_run_is_empty_and_creates_nothing() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, captured) = listed_in(&sandbox, &selector(None, false));
	assert_eq!(exit, Exit::Ok);
	assert_eq!(captured.out.text().unwrap(), "");
	assert!(!sandbox.app_root().exists());
}

#[test]
fn list_of_an_unreadable_root_is_io_error() {
	let blocker = tempfile::NamedTempFile::new().unwrap();
	let sandbox = Sandbox::new().unwrap().with_tmpdir(blocker.path());
	let (exit, captured) = listed_in(&sandbox, &selector(None, false));
	assert_eq!(exit, Exit::IoError);
	let err = captured.err.text().unwrap();
	assert!(err.starts_with("error: cannot read runs under "), "{err}");
}

#[test]
fn list_into_a_closed_pipe_ends_quietly() {
	let sandbox = sandbox_with_run_triple();
	let (mut stdio, err) = closed_stdout();
	let exit = list_on(&sandbox, &selector(None, false), &mut stdio);
	assert_eq!(exit, Exit::IoError);
	assert_eq!(err.text().unwrap(), "");
}

#[test]
fn list_output_failure_is_io_error() {
	let sandbox = sandbox_with_run_triple();
	for (out_budget, err_budget) in [(Some(0), None), (Some(0), Some(0))] {
		let mut stdio = failing(out_budget, err_budget);
		let exit = list_on(&sandbox, &selector(None, false), &mut stdio);
		assert_eq!(exit, Exit::IoError, "{out_budget:?} {err_budget:?}");
	}
}

#[test]
fn unwritable_warning_is_io_error() {
	let broken = RunSetting {
		warning: Some(Notice::from(prose!("unknown key run.agee"))),
		..RunSetting::DEFAULT
	};
	let sandbox = sandbox_with_run_triple().with_run_setting(broken);
	let mut stdio = failing(None, Some(0));
	let exit = list_on(&sandbox, &selector(None, false), &mut stdio);
	assert_eq!(exit, Exit::IoError);
}
