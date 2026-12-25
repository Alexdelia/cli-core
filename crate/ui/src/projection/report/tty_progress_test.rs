use crate::label;
use crate::report::{
	ReportDetailBlock, ReportOutcome, ReportProgress, ReportProgressRow, ReportRate,
};
use crate::resource;
use crate::test_support::report;
use crate::test_support::report_tty::{apply_text, step, tty};
use crate::test_support::script;
use std::time::Duration;

fn detail_block() -> ReportDetailBlock {
	ReportDetailBlock::new(
		resource::label(label!("patient-test")),
		Some("backend/test.rs:4:2".to_owned()),
		vec![vec![resource::label(label!("panic-body"))]],
	)
}

fn progress_snapshot(finished: u64) -> ReportProgress {
	ReportProgress {
		active_row_list: vec![ReportProgressRow::active(
			resource::label(label!("patient")),
			Some(finished),
			Some(2),
			Duration::from_secs(1),
		)],
		elapsed: Duration::from_secs(2),
		eta: Some(Duration::from_secs(3)),
		failed: 1,
		finished,
		rate: Some(ReportRate::new(0.5, "tests/s")),
		total: 4,
		wait_row_list: vec![ReportProgressRow::waiting(
			resource::label(label!("database")),
			Duration::from_secs(1),
		)],
	}
}

#[test]
fn progress_redraws_live_and_commit_keeps_details_atomic() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((10, 100))));
	step(&mut solo, &report::row_waiting(1, "api-test"));
	let drawn = apply_text(
		&mut solo,
		&script::timed(100, report::row_progress(1, progress_snapshot(1))),
	);
	assert!(
		drawn.contains("RUN api-test 0|1/4 2s 0.5 tests/s ETA 3s"),
		"{drawn:?}"
	);
	assert!(drawn.contains("RUN patient 1/2 1s"), "{drawn:?}");
	assert!(drawn.contains("WAIT database 1s"), "{drawn:?}");
	let updated = apply_text(
		&mut solo,
		&script::timed(200, report::row_progress(1, progress_snapshot(2))),
	);
	assert!(updated.contains("RUN api-test 1|1/4"), "{updated:?}");
	assert!(
		updated.starts_with('\u{1b}') || updated.starts_with('\r'),
		"{updated:?}"
	);
	assert_eq!(
		apply_text(&mut solo, &report::row_detail(1, detail_block())),
		""
	);
	let finished = apply_text(
		&mut solo,
		&report::row_finished(1, ReportOutcome::Failed, 5),
	);
	assert!(finished.contains("KO api-test 5ms\r\n"), "{finished:?}");
	assert!(finished.contains("error: patient-test\r\n"), "{finished:?}");
	assert!(
		finished.contains("backend/test.rs:4:2:\r\n"),
		"{finished:?}"
	);
	assert!(finished.contains("panic-body\r\n"), "{finished:?}");
	assert!(!finished.contains("RUN api-test"), "{finished:?}");
	assert!(!finished.contains("RUN patient"), "{finished:?}");
}

#[test]
fn parallel_detail_blocks_never_interleave() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((10, 100))));
	step(&mut solo, &report::row_waiting(1, "first"));
	step(
		&mut solo,
		&script::timed(100, report::row_started(1, "first")),
	);
	step(
		&mut solo,
		&script::timed(200, report::row_waiting(2, "second")),
	);
	step(
		&mut solo,
		&script::timed(300, report::row_progress(2, progress_snapshot(0))),
	);
	step(&mut solo, &report::row_detail(1, detail_block()));
	let second_detail = ReportDetailBlock::new(
		resource::label(label!("second-test")),
		None,
		vec![vec![resource::label(label!("second-body"))]],
	);
	step(&mut solo, &report::row_detail(2, second_detail));
	let first = apply_text(
		&mut solo,
		&report::row_finished(1, ReportOutcome::Failed, 5),
	);
	assert!(first.contains("KO first 5ms\r\n"), "{first:?}");
	assert!(first.contains("error: patient-test\r\n"), "{first:?}");
	assert!(!first.contains("second-test"), "{first:?}");
	assert!(first.contains("RUN second"), "{first:?}");
	assert!(!first.contains("RUN first"), "{first:?}");
	let second = apply_text(
		&mut solo,
		&report::row_finished(2, ReportOutcome::Failed, 6),
	);
	assert!(second.contains("KO second 6ms\r\n"), "{second:?}");
	assert!(second.contains("error: second-test\r\n"), "{second:?}");
	assert!(second.contains("second-body\r\n"), "{second:?}");
	assert!(!second.contains("patient-test"), "{second:?}");
	assert!(!second.contains("RUN"), "{second:?}");
}
