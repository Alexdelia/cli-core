use std::time::Duration;

use super::tty::ReportTty;
use crate::console::{Mode, StreamColor};
use crate::event::{Record, TaskOutcome};
use crate::label;
use crate::projection::{Frame, Sink};
use crate::report::{
	ReportConfig, ReportDetailBlock, ReportOutcome, ReportProgress, ReportProgressRow, ReportRate,
};
use crate::resource;
use crate::test_support::preset_mode::TTY;
use crate::test_support::report;
use crate::test_support::script;
use crate::test_support::solo::Solo;

fn live_mode() -> Mode {
	Mode {
		color: StreamColor {
			stderr: false,
			stdout: false,
		},
		..TTY
	}
}

fn tty(verbose: bool) -> Solo<ReportTty> {
	Solo::new(ReportTty::new(
		live_mode(),
		false,
		ReportConfig {
			all: false,
			detail_block_limit: 32,
			detail_line_limit: 20,
			diagnostic_limit: 32,
			verbose,
		},
	))
}

fn frame_text(frame: Frame) -> String {
	assert!(
		frame.0.iter().all(|entry| entry.0 == Sink::Stdout),
		"{frame:?}"
	);
	frame.0.into_iter().map(|entry| entry.1).collect()
}

fn apply_text(solo: &mut Solo<ReportTty>, record: &Record) -> String {
	frame_text(solo.apply(record))
}

fn step(solo: &mut Solo<ReportTty>, record: &Record) {
	let _text = apply_text(solo, record);
}

#[test]
fn active_rows_keep_activation_order_and_elapsed() {
	let mut solo = tty(false);
	assert_eq!(
		apply_text(&mut solo, &report::report_run_started(Some((6, 40)))),
		""
	);
	let first = apply_text(&mut solo, &report::row_waiting(1, "first"));
	assert!(first.contains("WAIT first"), "{first:?}");
	let second = apply_text(&mut solo, &report::row_waiting(2, "second"));
	assert!(second.starts_with("\r\x1b[J"), "{second:?}");
	assert!(
		second.find("WAIT first").unwrap() < second.find("WAIT second").unwrap(),
		"{second:?}"
	);
	let started = apply_text(&mut solo, &report::row_started(2, "second"));
	assert!(
		started.find("WAIT first").unwrap() < started.find("RUN second 0s").unwrap(),
		"{started:?}"
	);
	let ticked = apply_text(&mut solo, &script::timed(1000, script::run_tick()));
	assert!(ticked.contains("RUN second 1s"), "{ticked:?}");
	let third = apply_text(&mut solo, &report::row_waiting(3, "third"));
	assert!(third.contains("WAIT third"), "{third:?}");
	assert!(third.starts_with("\x1b[1F\x1b[J"), "{third:?}");
}

#[test]
fn held_live_region_suppresses_live_lines_until_release() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((6, 40))));
	step(&mut solo, &report::row_waiting(1, "first"));
	let first_erased = frame_text(solo.hold_live());
	assert_eq!(first_erased, "\r\x1b[J");
	let finished = apply_text(
		&mut solo,
		&report::row_finished(1, ReportOutcome::Passed, 4),
	);
	assert!(finished.contains("OK first 4ms"), "{finished:?}");
	assert!(!finished.contains("WAIT first"), "{finished:?}");
	assert_eq!(frame_text(solo.release_live()), "");
	step(&mut solo, &report::row_waiting(2, "second"));
	let second_erased = frame_text(solo.hold_live());
	assert_eq!(second_erased, "\r\x1b[J");
	let released = frame_text(solo.release_live());
	assert!(released.contains("WAIT second"), "{released:?}");
}

#[test]
fn finishing_rows_emit_atomic_blocks_around_global_notices() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	step(&mut solo, &report::row_waiting(1, "first"));
	step(&mut solo, &report::row_started(1, "first"));
	step(&mut solo, &report::row_waiting(2, "second"));
	step(&mut solo, &report::row_started(2, "second"));
	let first_diag = report::row_failing_diagnostic(1, "a.py", 1, "bad");
	let second_diag = report::row_failing_diagnostic(2, "b.py", 2, "worse");
	assert_eq!(apply_text(&mut solo, &first_diag), "");
	assert_eq!(apply_text(&mut solo, &second_diag), "");
	let global = apply_text(&mut solo, &report::global_warn("careful"));
	assert!(global.starts_with("\x1b[1F\x1b[J"), "{global:?}");
	assert!(global.contains("warning: careful\r\n"), "{global:?}");
	assert!(
		global.find("RUN first").unwrap() < global.find("RUN second").unwrap(),
		"{global:?}"
	);
	let finished = apply_text(
		&mut solo,
		&report::row_finished(2, ReportOutcome::Failed, 5),
	);
	assert!(finished.starts_with("\x1b[1F\x1b[J"), "{finished:?}");
	assert!(finished.contains("KO second 5ms\r\n"), "{finished:?}");
	assert!(
		finished.contains("error: b.py:2: worse\r\n"),
		"{finished:?}"
	);
	assert!(!finished.contains("a.py"), "{finished:?}");
	assert!(finished.contains("RUN first 0s"), "{finished:?}");
	assert!(!finished.contains("RUN second"), "{finished:?}");
	let last = apply_text(
		&mut solo,
		&report::row_finished(1, ReportOutcome::Failed, 9),
	);
	assert!(last.starts_with("\r\x1b[J"), "{last:?}");
	assert!(last.contains("KO first 9ms\r\n"), "{last:?}");
	assert!(last.contains("error: a.py:1: bad\r\n"), "{last:?}");
	assert!(!last.contains("WAIT"), "{last:?}");
	assert!(!last.contains("RUN"), "{last:?}");
}

#[test]
fn verbose_shows_live_trace_rows_and_hides_child_output() {
	let record_start = report::trace_started_with(10, "build", &["cargo", "build"]);
	let output_record = script::output(10, "raw child line");
	let mut hidden = tty(false);
	step(&mut hidden, &report::report_run_started(Some((6, 60))));
	assert_eq!(apply_text(&mut hidden, &record_start), "");
	assert_eq!(apply_text(&mut hidden, &output_record), "");
	step(&mut hidden, &report::row_waiting(1, "typos"));
	let finish = apply_text(
		&mut hidden,
		&report::trace_finished(10, TaskOutcome::Passed, 340),
	);
	assert_eq!(finish, "");
	let mut shown = tty(true);
	step(&mut shown, &report::report_run_started(Some((6, 60))));
	let live = apply_text(&mut shown, &record_start);
	assert!(live.contains("RUN  build cargo build"), "{live:?}");
	assert_eq!(apply_text(&mut shown, &output_record), "");
	let with_row = apply_text(&mut shown, &report::row_waiting(1, "typos"));
	assert!(
		with_row.find("build").unwrap() < with_row.find("WAIT typos").unwrap(),
		"{with_row:?}"
	);
	let ticked = apply_text(&mut shown, &script::timed(1000, script::run_tick()));
	assert!(ticked.contains("cargo build\t1s"), "{ticked:?}");
	assert!(!ticked.contains("raw child"), "{ticked:?}");
	let finished = apply_text(
		&mut shown,
		&report::trace_finished(10, TaskOutcome::Passed, 340),
	);
	assert!(
		finished.contains("OK   build cargo build\t340ms"),
		"{finished:?}"
	);
}

#[test]
fn resize_redraws_live_and_erase_clears_once() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((6, 40))));
	step(&mut solo, &report::row_waiting(1, "first"));
	let resized = apply_text(&mut solo, &script::resized(4, 20));
	assert!(resized.contains("WAIT first"), "{resized:?}");
	assert!(resized.starts_with("\r\x1b[J"), "{resized:?}");
	let erased = frame_text(solo.erase_live());
	assert_eq!(erased, "\r\x1b[J");
	assert_eq!(frame_text(solo.erase_live()), "");
	step(&mut solo, &report::row_started(1, "first"));
	let abandoned = frame_text(solo.abandon());
	assert_eq!(abandoned, "\r\n");
	assert_eq!(frame_text(solo.abandon()), "");
}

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
	let drawn = apply_text(&mut solo, &report::row_progress(1, progress_snapshot(1)));
	assert!(
		drawn.contains("RUN api-test 0|1/4 2s 0.5 tests/s ETA 3s"),
		"{drawn:?}"
	);
	assert!(drawn.contains("RUN patient 1/2 1s"), "{drawn:?}");
	assert!(drawn.contains("WAIT database 1s"), "{drawn:?}");
	let updated = apply_text(&mut solo, &report::row_progress(1, progress_snapshot(2)));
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
	step(&mut solo, &report::row_started(1, "first"));
	step(&mut solo, &report::row_waiting(2, "second"));
	step(&mut solo, &report::row_progress(2, progress_snapshot(0)));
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
