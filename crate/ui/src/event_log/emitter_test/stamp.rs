use std::fs::read_to_string;

use crate::event::{Event, Stream, TaskId, TaskOutcome};
use crate::event_log::EventLog;
use crate::label;
use crate::level::Level;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{header, line};
use crate::test_support::event_name::event_name_list;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::recorded;
use crate::test_support::run_input::{at, task_start};

#[test]
fn at_never_goes_backwards() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.info(at(100), None, Vec::new()).unwrap();
	log.info(at(40), None, Vec::new()).unwrap();
	log.task(at(10), TaskId(0), task_start(label!("build")))
		.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	let record_list = recorded(&run_dir).unwrap();
	assert_eq!(record_list[1].at, at(100));
	assert_eq!(record_list[2].at, at(100));
	assert_eq!(record_list[3].at, at(100));
	let finished = &record_list[record_list.len().saturating_sub(2)];
	assert_eq!(
		finished.event,
		Event::TaskFinished {
			duration_ms: 0,
			exit: None,
			outcome: TaskOutcome::Failed,
		}
	);
}

#[test]
fn task_takes_the_given_id() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.task(at(1), TaskId(7), task_start(label!("build")))
		.unwrap();
	log.output(at(2), TaskId(7), Stream::Stdout, line("x"))
		.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	let task_list: Vec<Option<TaskId>> = recorded(&run_dir)
		.unwrap()
		.iter()
		.map(|record| record.task)
		.collect();
	assert_eq!(task_list[1..3], [Some(TaskId(7)), Some(TaskId(7))]);
}

#[test]
fn debug_is_stamped_with_its_at_never_backwards() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.info(at(30), None, Vec::new()).unwrap();
	log.debug(
		at(45),
		Level::Debug,
		"proc".to_owned(),
		"spawned".to_owned(),
	)
	.unwrap();
	log.debug(at(20), Level::Warn, "proc".to_owned(), "spawned".to_owned())
		.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	let record_list = recorded(&run_dir).unwrap();
	assert_eq!(record_list[3].at, at(45));
	let debug = &record_list[2];
	assert_eq!(debug.at, at(45));
	assert_eq!(
		debug.event,
		Event::Debug {
			level: Level::Debug,
			message: "spawned".to_owned(),
			target: "proc".to_owned(),
		}
	);
}

#[test]
fn debug_and_tick_render_nothing() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.task(at(1), TaskId(0), task_start(label!("build")))
		.unwrap();
	log.tick(at(2), Some(TaskId(0))).unwrap();
	log.debug(at(3), Level::Debug, "proc".to_owned(), "spawned".to_owned())
		.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert!(
		!read_to_string(run_dir.join("run.log"))
			.unwrap()
			.contains("spawned")
	);
	let event_name_list = event_name_list(&run_dir);
	assert_eq!(event_name_list[2..4], ["tick", "debug"]);
}

#[test]
fn drop_closes_with_last_at() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.task(at(10), TaskId(0), task_start(label!("build")))
		.unwrap();
	log.output(at(70), TaskId(0), Stream::Stdout, line("x"))
		.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	let record_list = recorded(&run_dir).unwrap();
	let count = record_list.len();
	let finished = &record_list[count.saturating_sub(2)];
	let summary = &record_list[count.saturating_sub(1)];
	assert_eq!(
		finished.event,
		Event::TaskFinished {
			duration_ms: 60,
			exit: None,
			outcome: TaskOutcome::Failed,
		}
	);
	assert_eq!(finished.at, at(70));
	assert_eq!(
		summary.event,
		Event::Summary {
			cached: None,
			failed: None,
			duration_ms: 70,
			outcome: TaskOutcome::Failed,
			passed: 0,
			skipped: None,
			total: 1,
			waiting: 0,
		}
	);
}
