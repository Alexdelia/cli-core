use crate::test_support::open_run::debug_run;
use crate::test_support::shown::{executed, run_with, shown};
use app::Exit;
use app::test_support::sandbox::Sandbox;
use std::fs;
use ui::test_support::captured::{closed_stdout, failing};

const FOREIGN_RUN: &str = "2026-10-23T15:30:12+02:00_exec_1";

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
