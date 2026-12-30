use std::os::unix::fs::symlink;
use std::path::Path;
use std::time::Duration;

use crate::event::{Stream, TaskId, TaskOutcome};
use crate::event_log::EventLog;
use crate::label;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::{Captured, captured};
use crate::test_support::emit_input::{header, line, task_end};
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::{START, task_start};

const BUILD: TaskId = TaskId(0);

fn building_on_a_full_disk<'captured>(
	captured: &'captured mut Captured,
	root: &Path,
	line_count: u32,
) -> EventLog<'captured> {
	let mut log = EventLog::open(
		&mut captured.stdio,
		root,
		header(),
		PLAIN,
		START,
		DEFAULT_RETENTION,
	)
	.unwrap();
	symlink("/dev/full", log.run_dir().join("build.log")).unwrap();
	log.task(START, BUILD, task_start(label!("build"))).unwrap();
	for number in 0..line_count {
		let text = format!("n{number}");
		log.output(START, BUILD, Stream::Stdout, line(&text))
			.unwrap();
	}
	log
}

fn fail(log: &mut EventLog<'_>) {
	log.finish_task(START, BUILD, task_end(TaskOutcome::Failed, Duration::ZERO))
		.unwrap();
}

#[test]
fn short_output_is_shown_whole_without_its_log() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = building_on_a_full_disk(&mut captured, &root, 2);
	fail(&mut log);
	let _outcome = log.finish(START, Duration::ZERO).unwrap();
	let err = captured.err.text().unwrap();
	assert_eq!(err.matches("No space left on device").count(), 1, "{err}");
	assert_eq!(
		captured.out.text().unwrap(),
		"build $\nbuild | n0\nbuild | n1\nKO build 0ms\nKO 0|1/1 0ms\n"
	);
}

#[test]
fn cut_output_counts_its_lines_and_names_no_log() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = building_on_a_full_disk(&mut captured, &root, 600);
	fail(&mut log);
	drop(log);
	let out = captured.out.text().unwrap();
	assert!(out.starts_with("build $\nbuild | n100\n"), "{out}");
	assert!(
		out.contains("build | n599\nbuild = 500/600\nKO build 0ms\n"),
		"{out}"
	);
}

#[test]
fn running_task_has_no_log_path_once_a_flush_lost_it() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = building_on_a_full_disk(&mut captured, &root, 2);
	assert_eq!(
		log.log_path(BUILD),
		Some(log.run_dir().join("build.log").as_path())
	);
	log.flush().unwrap();
	assert_eq!(log.log_path(BUILD), None);
}
