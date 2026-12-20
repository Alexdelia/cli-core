#![cfg(feature = "report")]

use crate::event::{Event, ReportRowId, TaskId, TaskOutcome};
use crate::label;
use crate::report::{
	ReportDetailBlock, ReportOutcome, ReportProgress, ReportProgressRow, ReportRate,
};
use crate::resource;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::clock;
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::recorded;
use crate::test_support::report_log::{finish_row, open_report, waiting_row};
use clock::Clock as _;
use std::time::Duration;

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
