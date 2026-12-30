use std::time::Duration;

use clock::Clock as _;

use crate::event::{Event, Stream, TaskId, TaskOutcome};
use crate::event_log::EventLog;
use crate::label;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, line, oversized_line, task_end};
use crate::test_support::failing_writer::failing_event_opener;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::event_list;
use crate::test_support::run_input::task_start;

fn last_two(event_list: &[Event]) -> &[Event] {
	&event_list[event_list.len().saturating_sub(2)..]
}

fn summary_event(duration_ms: u64, outcome: TaskOutcome, passed: u64, total: u64) -> Event {
	Event::Summary {
		cached: None,
		duration_ms,
		failed: None,
		outcome,
		passed,
		skipped: None,
		total,
		waiting: 0,
	}
}

#[test]
fn finish_closes_running_task_as_failed() {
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
	let passed = TaskId(0);
	log.task(clock.now(), passed, task_start(label!("a")))
		.unwrap();
	log.task(clock.now(), TaskId(1), task_start(label!("b")))
		.unwrap();
	log.finish_task(
		clock.now(),
		passed,
		task_end(TaskOutcome::Passed, Duration::ZERO),
	)
	.unwrap();
	clock.advance(Duration::from_millis(7));
	let run_dir = log.run_dir().to_path_buf();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Failed
	);
	let event_list = event_list(&run_dir).unwrap();
	assert_eq!(
		last_two(&event_list),
		[
			Event::TaskFinished {
				duration_ms: 7,
				exit: None,
				outcome: TaskOutcome::Failed,
			},
			summary_event(7, TaskOutcome::Failed, 1, 2),
		]
	);
}

#[test]
fn finish_failed_fails_a_passing_run() {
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
	let passed = TaskId(0);
	log.task(clock.now(), passed, task_start(label!("a")))
		.unwrap();
	log.finish_task(
		clock.now(),
		passed,
		task_end(TaskOutcome::Passed, Duration::ZERO),
	)
	.unwrap();
	clock.advance(Duration::from_millis(3));
	let run_dir = log.run_dir().to_path_buf();
	assert_eq!(
		log.finish_failed(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Failed
	);
	assert_eq!(
		event_list(&run_dir).unwrap().last(),
		Some(&summary_event(3, TaskOutcome::Failed, 1, 1))
	);
}

#[test]
fn dropped_log_writes_summary() {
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
	log.task(clock.now(), TaskId(1), task_start(label!("build")))
		.unwrap();
	clock.advance(Duration::from_secs(2));
	log.info(clock.now(), None, Vec::new()).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	let event_list = event_list(&run_dir).unwrap();
	assert_eq!(
		last_two(&event_list),
		[
			Event::TaskFinished {
				duration_ms: 2000,
				exit: None,
				outcome: TaskOutcome::Failed,
			},
			summary_event(2000, TaskOutcome::Failed, 0, 1),
		]
	);
	assert!(
		captured
			.out
			.text()
			.unwrap()
			.ends_with("KO 0|1/1 2s 000ms\n")
	);
}

#[test]
fn dropped_without_task_is_still_failed() {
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
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert_eq!(
		event_list(&run_dir).unwrap().last(),
		Some(&summary_event(0, TaskOutcome::Failed, 0, 0))
	);
}

fn assert_autowrap_restored(text: &str) {
	let last_off = text.rfind("\x1b[?7l").unwrap();
	let last_on = text.rfind("\x1b[?7h").unwrap();
	assert!(last_on > last_off, "{text:?}");
}

#[test]
fn dropped_log_restores_autowrap() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((10, 80)));
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	log.output(clock.now(), build, Stream::Stdout, line("compiling"))
		.unwrap();
	drop(log);
	assert_autowrap_restored(&captured.out.text().unwrap());
}

#[test]
fn dropped_without_a_log_restores_autowrap() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((10, 80)));
	let clock = clock();
	let mut log = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		&failing_event_opener(1),
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	log.output(clock.now(), build, Stream::Stdout, line("compiling"))
		.unwrap();
	log.flush().unwrap();
	assert!(log.is_broken());
	assert!(captured.out.text().unwrap().contains("\x1b[?7l"));
	drop(log);
	assert_autowrap_restored(&captured.out.text().unwrap());
}

fn dropped_after_first_task(accepted_write_count: usize) -> String {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&failing_event_opener(accepted_write_count),
	)
	.unwrap();
	log.task(clock.now(), TaskId(1), task_start(label!("build")))
		.unwrap();
	log.output(clock.now(), TaskId(0), Stream::Stdout, oversized_line())
		.unwrap();
	drop(log);
	captured.out.text().unwrap()
}

#[test]
fn dropped_without_a_log_ends_like_every_other_run() {
	let without_log = dropped_after_first_task(1);
	assert!(without_log.ends_with("KO 0|1/1 0ms\n"), "{without_log}");
	assert_eq!(without_log, dropped_after_first_task(usize::MAX));
}
