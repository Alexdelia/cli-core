use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use app::test_support::fixed_run_setting::FixedRunSetting;
use app::test_support::sandbox::Sandbox;
use app::{Exit, RunSetting};
use ui::test_support::captured::{Captured, closed_stdout, failing};
use ui::test_support::captured_on::captured_on;
use ui::test_support::run_input::START;
use ui::{ChildLine, Level, Stream, TaskId, TaskOutcome, Terminal, TerminalSize, label};

use crate::test_support::open_run::{finished_task, open_log, passed_task, started_task};
use crate::test_support::scoped_app::{FIRST, SECOND, inside, scoped};
use crate::test_support::shown::{executed, executed_in, run_with, shown, shown_in};

const FOREIGN_RUN: &str = "2026-10-23T15:30:12+02:00_exec_1";
const POINTED: bool = true;
const UNPOINTED: bool = false;
const SIZED_TERMINAL: Terminal = Terminal {
	is_terminal: true,
	size: Some(TerminalSize { cols: 80, rows: 24 }),
	stderr_is_terminal: true,
};

fn on_terminal(sandbox: &Sandbox, word_list: &[&str]) -> Captured {
	shown_in(sandbox, captured_on(SIZED_TERMINAL), word_list).1
}

fn failed_run_with_output(sandbox: &Sandbox, pointed: bool) -> (PathBuf, Captured) {
	let mut live = captured_on(Terminal::default());
	let mut log = open_log(&mut live.stdio, &sandbox.log_root());
	started_task(&mut log, 0, label!("build"));
	log.output(
		START,
		TaskId(0),
		Stream::Stdout,
		ChildLine::new("error[E0425]"),
	)
	.unwrap();
	finished_task(&mut log, 0, TaskOutcome::Failed);
	if pointed {
		log.log_pointer(START, None, &label!("build")).unwrap();
	}
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(START, Duration::ZERO).unwrap();
	(run_dir, live)
}

fn debug_run(sandbox: &Sandbox) -> Captured {
	let mut live = captured_on(Terminal::default());
	let mut log = open_log(&mut live.stdio, &sandbox.log_root());
	log.debug(
		START,
		Level::Warn,
		"proc::session::run_task".to_owned(),
		"cannot read stdout".to_owned(),
	)
	.unwrap();
	passed_task(&mut log, 0, "build");
	log.debug(
		START,
		Level::Debug,
		"once::validity".to_owned(),
		"cache hit".to_owned(),
	)
	.unwrap();
	let _outcome = log.finish(START, Duration::ZERO).unwrap();
	live
}

fn scoped_exec(sandbox: &mut Sandbox, run_setting: RunSetting, task_label: &str) -> String {
	sandbox.run_setting = FixedRunSetting(run_setting);
	let out = executed(sandbox, task_label);
	assert!(out.contains(&format!("OK {task_label} ")), "{out}");
	out
}

#[test]
fn report_tool_picks_latest_of_this_scope() {
	let mut sandbox = scoped(Sandbox::new().unwrap(), inside(FIRST));
	let in_first = scoped_exec(&mut sandbox, inside(FIRST), "one");
	let in_second = scoped_exec(&mut sandbox, inside(SECOND), "two");
	let outside = scoped_exec(&mut sandbox, RunSetting::DEFAULT, "out");
	for (run_setting, expected) in [
		(inside(FIRST), &in_first),
		(inside(SECOND), &in_second),
		(RunSetting::DEFAULT, &outside),
	] {
		sandbox.run_setting = FixedRunSetting(run_setting);
		for view in ["report", "replay"] {
			let (exit, captured) = shown(&sandbox, &["demo", view, "exec"]);
			assert_eq!(exit, Exit::Ok, "{view} {expected}");
			assert_eq!(&captured.out.text().unwrap(), expected, "{view}");
		}
	}
	sandbox.run_setting = FixedRunSetting(inside(FIRST));
	let (exit, any) = shown(&sandbox, &["demo", "report", "exec", "--any-scope"]);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(any.out.text().unwrap(), outside);
}

#[test]
fn report_tool_without_a_run_names_the_process_and_its_scope() {
	let mut sandbox = scoped(Sandbox::new().unwrap(), inside(SECOND));
	let _in_second = scoped_exec(&mut sandbox, inside(SECOND), "two");
	sandbox.run_setting = FixedRunSetting(inside(FIRST));
	let (exit, report) = shown(&sandbox, &["demo", "report", "exec"]);
	assert_eq!(exit, Exit::Unavailable);
	assert_eq!(report.out.text().unwrap(), "");
	assert_eq!(
		report.err.text().unwrap(),
		"error: no run of exec in this workspace /srv/first\nhelp: --any-workspace searches every workspace\n"
	);
}

#[test]
fn replay_equals_live() {
	let sandbox = Sandbox::new().unwrap();
	let option_list = ["--live=always", "--color=always"];
	let live = executed_in(
		&sandbox,
		captured_on(Terminal::default()),
		&option_list,
		"built",
	);
	let (exit, replay) = shown(
		&sandbox,
		&[
			"demo",
			"--live=always",
			"--color=always",
			"replay",
			"latest",
		],
	);
	assert_eq!(exit, Exit::Ok);
	assert!(live.out.text().unwrap().contains("\x1b["));
	assert_eq!(replay.out.text().unwrap(), live.out.text().unwrap());
	assert_eq!(replay.err.text().unwrap(), live.err.text().unwrap());
}

#[test]
fn replay_on_a_terminal_of_a_sizeless_run_is_plain() {
	let sandbox = Sandbox::new().unwrap();
	let live = executed(&sandbox, "built");
	let replay = on_terminal(&sandbox, &["demo", "--color=never", "replay", "latest"]);
	let report = on_terminal(&sandbox, &["demo", "--color=never", "report", "latest"]);
	assert_eq!(replay.out.text().unwrap(), live);
	assert_eq!(report.out.text().unwrap(), live);
	assert!(!replay.out.text().unwrap().contains('\x1b'));
}

#[test]
fn replay_on_a_terminal_of_a_sized_run_draws_the_terminal_view() {
	let sandbox = Sandbox::new().unwrap();
	let live = executed_in(&sandbox, captured_on(SIZED_TERMINAL), &[], "built");
	let replay = on_terminal(&sandbox, &["demo", "replay", "latest"]);
	assert!(live.out.text().unwrap().contains("\x1b["));
	assert_eq!(replay.out.text().unwrap(), live.out.text().unwrap());
}

#[test]
fn replay_latest_keeps_live_log_path() {
	let sandbox = Sandbox::new().unwrap();
	let (run_dir, live) = failed_run_with_output(&sandbox, UNPOINTED);
	let (exit, replay) = shown(&sandbox, &["demo", "replay", "latest"]);
	assert_eq!(exit, Exit::Ok);
	let text = replay.out.text().unwrap();
	assert_eq!(text, live.out.text().unwrap());
	assert!(
		text.contains(&format!(
			"\nbuild = {}\n",
			run_dir.join("build.log").display()
		)),
		"{text}"
	);
	assert!(!text.contains("/latest/"), "{text}");
}

#[test]
fn replay_of_a_log_pointer_equals_live() {
	let sandbox = Sandbox::new().unwrap();
	let (_, unpointed) = failed_run_with_output(&sandbox, UNPOINTED);
	let (_, live) = failed_run_with_output(&sandbox, POINTED);
	let (exit, replay) = shown(&sandbox, &["demo", "replay", "latest"]);
	assert_eq!(exit, Exit::Ok);
	let text = replay.out.text().unwrap();
	assert_eq!(text, live.out.text().unwrap());
	assert_ne!(text, unpointed.out.text().unwrap());
}

#[test]
fn replay_and_report_latest_word_show_the_latest_run() {
	let sandbox = Sandbox::new().unwrap();
	let live = executed(&sandbox, "built");
	for view in ["replay", "report"] {
		let (exit, captured) = shown(&sandbox, &["demo", view, "latest"]);
		assert_eq!(exit, Exit::Ok, "{view}");
		assert_eq!(captured.out.text().unwrap(), live, "{view}");
		assert_eq!(captured.err.text().unwrap(), "", "{view}");
	}
}

#[test]
fn replay_error_follows_the_markup_flag() {
	let sandbox = Sandbox::new().unwrap();
	let (_, replay) = shown(&sandbox, &["demo", "--markup", "replay", "latest"]);
	assert_eq!(
		replay.err.text().unwrap(),
		format!(
			"{{keyword}}error{{/}}: no run recorded yet under {{path.file}}{}{{/}}\n",
			sandbox.log_root().display()
		)
	);
}

#[test]
fn replay_other_schema_is_data_error() {
	let sandbox = Sandbox::new().unwrap();
	let run_dir = sandbox
		.recorded_run(
			FOREIGN_RUN,
			"{\"seq\":0,\"event\":{\"run_started\":{\"schema\":99}}}\n",
		)
		.unwrap();
	let (exit, replay) = shown(&sandbox, &["demo", "replay", FOREIGN_RUN]);
	assert_eq!(exit, Exit::DataError);
	assert_eq!(
		replay.err.text().unwrap(),
		format!(
			"error: run {} has schema 99, this version reads schema 3\n",
			run_dir.display()
		)
	);
}

#[test]
fn report_corrupt_log_is_data_error() {
	let sandbox = Sandbox::new().unwrap();
	let _run_dir = sandbox.recorded_run(FOREIGN_RUN, "{\n").unwrap();
	let (exit, _) = shown(&sandbox, &["demo", "report", FOREIGN_RUN]);
	assert_eq!(exit, Exit::DataError);
}

#[test]
fn replay_missing_event_log_is_io_error() {
	let sandbox = Sandbox::new().unwrap();
	fs::create_dir_all(sandbox.log_root().join(FOREIGN_RUN)).unwrap();
	let (exit, replay) = shown(&sandbox, &["demo", "replay", FOREIGN_RUN]);
	assert_eq!(exit, Exit::IoError);
	let err = replay.err.text().unwrap();
	assert!(
		err.starts_with("error: cannot read the event log "),
		"{err}"
	);
}

#[test]
fn replay_into_a_closed_pipe_ends_quietly() {
	let sandbox = Sandbox::new().unwrap();
	let _live = executed(&sandbox, "built");
	for view in ["replay", "report"] {
		let (mut stdio, err) = closed_stdout();
		let exit = run_with(sandbox.context(&mut stdio), &["demo", view, "latest"]);
		assert_eq!(exit, Exit::IoError, "{view}");
		let stderr = err.text().unwrap();
		assert!(stderr.is_empty(), "{view}: {stderr}");
	}
}

#[test]
fn replay_output_failure_is_io_error() {
	let sandbox = Sandbox::new().unwrap();
	let _live = debug_run(&sandbox);
	for (out_budget, err_budget) in [(Some(0), None), (Some(0), Some(0)), (None, Some(0))] {
		let mut stdio = failing(out_budget, err_budget);
		let word_list = ["demo", "replay", "--debug", "latest"];
		let exit = run_with(sandbox.context(&mut stdio), &word_list);
		assert_eq!(exit, Exit::IoError, "{out_budget:?} {err_budget:?}");
	}
}

#[test]
fn replay_with_debug_prints_each_debug_record_on_stderr() {
	let sandbox = Sandbox::new().unwrap();
	let live = debug_run(&sandbox);
	for view in ["replay", "report"] {
		let (exit, captured) = shown(&sandbox, &["demo", view, "--debug", "latest"]);
		assert_eq!(exit, Exit::Ok, "{view}");
		assert_eq!(
			captured.out.text().unwrap(),
			live.out.text().unwrap(),
			"{view}"
		);
		assert_eq!(
			captured.err.text().unwrap(),
			"debug: warn proc::session::run_task: cannot read stdout\ndebug: once::validity: cache hit\n",
			"{view}"
		);
	}
}

#[test]
fn replay_without_debug_hides_them() {
	let sandbox = Sandbox::new().unwrap();
	let live = debug_run(&sandbox);
	for view in ["replay", "report"] {
		let (exit, captured) = shown(&sandbox, &["demo", view, "latest"]);
		assert_eq!(exit, Exit::Ok, "{view}");
		assert_eq!(
			captured.out.text().unwrap(),
			live.out.text().unwrap(),
			"{view}"
		);
		assert!(captured.err.text().unwrap().is_empty(), "{view}");
	}
}
