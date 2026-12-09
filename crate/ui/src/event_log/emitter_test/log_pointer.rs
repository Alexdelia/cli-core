use std::path::Path;

use clock::Clock as _;

use crate::console::Stdio;
use crate::event::{Stream, TaskId};
use crate::event_log::EventLog;
use crate::label;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, line};
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::task_start;

fn opened<'stdio>(stdio: &'stdio mut Stdio, root: &Path) -> EventLog<'stdio> {
	EventLog::open(
		stdio,
		root,
		header(),
		PLAIN,
		clock().now(),
		DEFAULT_RETENTION,
	)
	.unwrap()
}

#[test]
fn log_pointer_names_the_log_of_a_task_that_printed_lines() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = opened(&mut captured.stdio, &root);
	let tool = TaskId(0);
	log.task(clock.now(), tool, task_start(label!("ruff-check")))
		.unwrap();
	log.output(clock.now(), tool, Stream::Stdout, line("bad"))
		.unwrap();
	log.log_pointer(clock.now(), None, &label!("ruff-check"))
		.unwrap();
	let log_path = log.run_dir().join("ruff-check.log");
	log.flush().unwrap();
	let printed = captured.out.text().unwrap();
	assert!(
		printed.contains(&log_path.display().to_string()),
		"{printed}"
	);
}

#[test]
fn log_pointer_is_silent_for_a_task_that_printed_nothing() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = opened(&mut captured.stdio, &root);
	log.task(clock.now(), TaskId(0), task_start(label!("ruff-check")))
		.unwrap();
	log.log_pointer(clock.now(), None, &label!("ruff-check"))
		.unwrap();
	log.flush().unwrap();
	assert!(!captured.out.text().unwrap().contains(".log"));
}

#[test]
fn log_pointer_is_silent_for_a_label_that_never_ran() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = opened(&mut captured.stdio, &root);
	log.log_pointer(clock.now(), None, &label!("ruff-check"))
		.unwrap();
	log.flush().unwrap();
	assert!(!captured.out.text().unwrap().contains(".log"));
}
