#![cfg(feature = "report")]

use std::fs;
use std::path::Path;
use std::time::Duration;

use clock::Clock as _;
use jiff::Timestamp;

use crate::console::Stdio;
use crate::event::{Event, ReportRowId, TaskId, TaskOutcome};
use crate::event_log::EventLog;
use crate::label;
use crate::report::{
	ReportConfig, ReportDetailBlock, ReportOutcome, ReportProgress, ReportProgressRow, ReportRate,
};
use crate::resource::{self, Label};
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, task_end};
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::{event_list, recorded};
use crate::test_support::run_input::task_start;

fn open_report<'stdio>(stdio: &'stdio mut Stdio, root: &Path) -> EventLog<'stdio> {
	EventLog::open_report(
		stdio,
		root,
		header(),
		PLAIN,
		clock().now(),
		DEFAULT_RETENTION,
		ReportConfig::default(),
	)
	.unwrap()
}

fn waiting_row(log: &mut EventLog<'_>, at: Timestamp, index: u32, label: Label) -> ReportRowId {
	let id = ReportRowId(TaskId(index));
	log.report_waiting(at, id, label).unwrap();
	id
}

fn finish_row(
	log: &mut EventLog<'_>,
	at: Timestamp,
	id: ReportRowId,
	outcome: ReportOutcome,
	duration: Duration,
) {
	log.report_finished(at, id, outcome, duration).unwrap();
}

fn mixed_report_run() -> (TaskOutcome, Vec<Event>) {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = open_report(&mut captured.stdio, &root);
	let at = clock.now();
	let trace = TaskId(10);
	log.task(at, trace, task_start(label!("internal"))).unwrap();
	log.finish_task(
		at,
		trace,
		task_end(TaskOutcome::Passed, Duration::from_millis(1)),
	)
	.unwrap();
	let passed = waiting_row(&mut log, at, 1, label!("typos"));
	log.report_started(at, passed, label!("typos")).unwrap();
	finish_row(
		&mut log,
		at,
		passed,
		ReportOutcome::Passed,
		Duration::from_millis(12),
	);
	let cached = waiting_row(&mut log, at, 2, label!("clippy"));
	finish_row(&mut log, at, cached, ReportOutcome::Cached, Duration::ZERO);
	let skipped = waiting_row(&mut log, at, 3, label!("front-prep"));
	finish_row(
		&mut log,
		at,
		skipped,
		ReportOutcome::Skipped,
		Duration::ZERO,
	);
	let failed = waiting_row(&mut log, at, 4, label!("python-lint"));
	finish_row(
		&mut log,
		at,
		failed,
		ReportOutcome::Failed,
		Duration::from_millis(4),
	);
	let run_dir = log.run_dir().to_path_buf();
	let outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	(outcome, event_list(&run_dir).unwrap())
}

#[test]
fn report_mode_counts_only_report_rows_and_emits_failed_count() {
	let (outcome, event_list) = mixed_report_run();
	assert_eq!(outcome, TaskOutcome::Failed);
	assert!(matches!(
		&event_list[0],
		Event::RunStarted(header) if header.report_mode
	));
	assert_eq!(
		event_list.last(),
		Some(&Event::Summary {
			duration_ms: 0,
			failed: Some(1),
			outcome: TaskOutcome::Failed,
			passed: 1,
			total: 2,
		})
	);
}

#[test]
fn all_cached_report_is_passed_with_zero_executed() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = open_report(&mut captured.stdio, &root);
	let cached = waiting_row(&mut log, clock.now(), 0, label!("clippy"));
	finish_row(
		&mut log,
		clock.now(),
		cached,
		ReportOutcome::Cached,
		Duration::ZERO,
	);
	let run_dir = log.run_dir().to_path_buf();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Passed
	);
	assert_eq!(
		event_list(&run_dir).unwrap().last(),
		Some(&Event::Summary {
			duration_ms: 0,
			failed: Some(0),
			outcome: TaskOutcome::Passed,
			passed: 0,
			total: 0,
		})
	);
}

#[test]
fn forced_failure_marks_report_summary_failed_with_failed_count() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = open_report(&mut captured.stdio, &root);
	let passed = waiting_row(&mut log, clock.now(), 0, label!("typos"));
	finish_row(
		&mut log,
		clock.now(),
		passed,
		ReportOutcome::Passed,
		Duration::ZERO,
	);
	let run_dir = log.run_dir().to_path_buf();
	assert_eq!(
		log.finish_failed(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Failed
	);
	assert_eq!(
		event_list(&run_dir).unwrap().last(),
		Some(&Event::Summary {
			duration_ms: 0,
			failed: Some(0),
			outcome: TaskOutcome::Failed,
			passed: 1,
			total: 1,
		})
	);
}

#[test]
fn close_marks_open_report_rows_skipped_without_counting_them() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = open_report(&mut captured.stdio, &root);
	let id = waiting_row(&mut log, clock.now(), 0, label!("typos"));
	log.report_started(clock.now(), id, label!("typos"))
		.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let closed = log.finish(clock.now(), clock.elapsed()).unwrap();
	assert_eq!(closed, TaskOutcome::Passed);
	let record_list = recorded(&run_dir).unwrap();
	assert!(record_list.iter().any(|record| {
		record.event
			== Event::ReportRowFinished {
				duration_ms: 0,
				outcome: ReportOutcome::Skipped,
			}
			&& record.task == Some(TaskId(0))
	}));
	assert!(matches!(
		record_list.last().map(|record| &record.event),
		Some(Event::Summary {
			duration_ms: 0,
			failed: Some(0),
			outcome: TaskOutcome::Passed,
			passed: 0,
			total: 0,
		})
	));
}

#[test]
fn non_report_summary_omits_failed_key() {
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
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let summary = recorded(&run_dir).unwrap().pop().unwrap();
	assert_eq!(
		summary.event,
		Event::Summary {
			duration_ms: 0,
			failed: None,
			outcome: TaskOutcome::Passed,
			passed: 0,
			total: 0,
		}
	);
	let text = fs::read_to_string(run_dir.join(crate::EVENT_FILE_NAME)).unwrap();
	assert!(!text.contains(r#""failed""#), "{text}");
}

fn progress_snapshot() -> ReportProgress {
	ReportProgress {
		active_row_list: vec![ReportProgressRow::active(
			resource::label(label!("batch")),
			Some(0),
			Some(2),
			Duration::from_secs(1),
		)],
		elapsed: Duration::from_secs(2),
		eta: Some(Duration::from_secs(4)),
		failed: 0,
		finished: 1,
		rate: Some(ReportRate::new(0.5, "tests/s")),
		total: 4,
		wait_row_list: Vec::new(),
	}
}

fn detail_snapshot() -> ReportDetailBlock {
	ReportDetailBlock::new(
		resource::label(label!("patient::create_test")),
		Some("backend/test.rs:42:5".to_owned()),
		vec![vec![resource::label(label!("failed"))]],
	)
}

fn row_record_list(
	record_list: Vec<crate::Record>,
	id: ReportRowId,
) -> Vec<(Option<TaskId>, Event)> {
	record_list
		.into_iter()
		.filter(|record| record.task == Some(id.0))
		.map(|record| (record.task, record.event))
		.collect()
}

#[test]
fn report_progress_and_detail_emit_in_call_order_on_the_row() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = open_report(&mut captured.stdio, &root);
	let at = clock.now();
	let id = waiting_row(&mut log, at, 0, label!("api-test"));
	log.report_started(at, id, label!("api-test")).unwrap();
	let (progress, block) = (progress_snapshot(), detail_snapshot());
	log.report_progress(at, id, progress.clone()).unwrap();
	log.report_detail(at, id, block.clone()).unwrap();
	finish_row(
		&mut log,
		at,
		id,
		ReportOutcome::Failed,
		Duration::from_millis(5),
	);
	let run_dir = log.run_dir().to_path_buf();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Failed
	);
	let row_records = row_record_list(recorded(&run_dir).unwrap(), id);
	assert_eq!(
		row_records,
		[
			(
				Some(id.0),
				Event::ReportRowWaiting {
					label: label!("api-test"),
				},
			),
			(
				Some(id.0),
				Event::ReportRowStarted {
					label: label!("api-test"),
				},
			),
			(Some(id.0), Event::ReportProgress { progress },),
			(Some(id.0), Event::ReportDetail { block }),
			(
				Some(id.0),
				Event::ReportRowFinished {
					duration_ms: 5,
					outcome: ReportOutcome::Failed,
				},
			),
		]
	);
}
