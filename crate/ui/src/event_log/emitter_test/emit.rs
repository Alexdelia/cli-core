use std::thread;
use std::time::Duration;

use clock::Clock as _;
use jiff::Timestamp;

use crate::event::{Event, Stream, TaskId, TaskOutcome};
use crate::event_log::EventLog;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, line, task_end};
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::{event_list, recorded};
use crate::test_support::run_input::{START_SECOND, task_start};
use crate::{label, prose, resource};

#[test]
fn emit_order_and_seq() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	clock.advance(Duration::from_millis(10));
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	clock.advance(Duration::from_millis(20));
	log.info(
		clock.now(),
		Some(build),
		vec![resource::label(label!("docker"))],
	)
	.unwrap();
	clock.advance(Duration::from_millis(30));
	log.error(clock.now(), None, prose!("broken")).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	let record_list = recorded(&run_dir).unwrap();
	let seq_list: Vec<u64> = record_list.iter().map(|record| record.seq).collect();
	assert_eq!(seq_list, [0, 1, 2, 3, 4, 5]);
	let start = Timestamp::from_second(START_SECOND).unwrap();
	let offset_list: Vec<i128> = record_list
		.iter()
		.map(|record| record.at.duration_since(start).as_millis())
		.collect();
	assert_eq!(offset_list, [0, 10, 30, 60, 60, 60]);
	assert_eq!(record_list[1].task, Some(build));
	assert_eq!(record_list[2].task, Some(build));
	assert_eq!(record_list[3].task, None);
}

#[test]
fn finish_task_records_the_measured_duration() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	clock.advance(Duration::from_secs(3));
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Passed, Duration::from_millis(1250)),
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Passed
	);
	assert_eq!(
		event_list(&run_dir).unwrap()[2],
		Event::TaskFinished {
			duration_ms: 1250,
			exit: None,
			outcome: TaskOutcome::Passed,
		}
	);
}

#[test]
fn unknown_or_finished_task_is_ignored() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let skipped = TaskId(0);
	log.task(clock.now(), skipped, task_start(label!("lint")))
		.unwrap();
	log.finish_task(
		clock.now(),
		skipped,
		task_end(TaskOutcome::Skipped, Duration::ZERO),
	)
	.unwrap();
	log.finish_task(
		clock.now(),
		skipped,
		task_end(TaskOutcome::Failed, Duration::ZERO),
	)
	.unwrap();
	log.finish_task(
		clock.now(),
		TaskId(99),
		task_end(TaskOutcome::Failed, Duration::ZERO),
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Passed
	);
	let event_list = event_list(&run_dir).unwrap();
	assert_eq!(event_list.len(), 4);
	assert_eq!(
		event_list[3],
		Event::Summary {
			duration_ms: 0,
			outcome: TaskOutcome::Passed,
			passed: 0,
			total: 1,
		}
	);
}

#[test]
fn event_log_moves_to_another_thread() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let outcome = thread::scope(|scope| {
		scope
			.spawn(move || log.finish(clock.now(), clock.elapsed()))
			.join()
			.unwrap()
	});
	assert_eq!(outcome.unwrap(), TaskOutcome::Passed);
	assert_eq!(captured.out.text().unwrap(), "OK 0|0/0 0ms\n");
}

#[test]
fn emit_partial_records_task_partial() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	clock.advance(Duration::from_millis(10));
	log.partial(clock.now(), build, Stream::Stderr, line("50%"))
		.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let out = captured.out.text().unwrap();
	drop(log);
	let record_list = recorded(&run_dir).unwrap();
	assert_eq!(record_list[2].task, Some(build));
	assert_eq!(
		record_list[2].event,
		Event::TaskPartial {
			line: line("50%"),
			stream: Stream::Stderr,
		}
	);
	assert_eq!(out, "");
	assert!(!run_dir.join("build.log").exists());
}
