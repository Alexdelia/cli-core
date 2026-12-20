#![cfg(feature = "report")]

use crate::console::Mode;
use crate::event::{ReportRowId, TaskId, TaskOutcome};
use crate::event_log::EventLog;
use crate::label;
use crate::report::{
	ReportConfig, ReportDetailBlock, ReportOutcome, ReportProgress, ReportProgressRow, ReportRate,
};
use crate::resource;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, task_end};
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::report_log::replay;
use crate::test_support::run_input::task_start;
use clock::Clock as _;
use clock::ManualClock;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn progress_snapshot(finished: u64) -> ReportProgress {
	ReportProgress {
		active_row_list: vec![ReportProgressRow::active(
			resource::label(label!("patient")),
			Some(finished),
			Some(2),
			Duration::from_secs(1),
		)],
		elapsed: Duration::from_secs(92),
		eta: Some(Duration::from_secs(68)),
		failed: 1,
		finished,
		rate: Some(ReportRate::new(4.5, "tests/s")),
		total: 1037,
		wait_row_list: vec![ReportProgressRow::waiting(
			resource::label(label!("database")),
			Duration::from_secs(1),
		)],
	}
}

fn progress_detail_block() -> ReportDetailBlock {
	ReportDetailBlock::new(
		resource::label(label!("patient-test")),
		Some("backend/test.rs:4:2".to_owned()),
		vec![vec![resource::label(label!("panic-body"))]],
	)
}

fn emit_progress_report_events(log: &mut EventLog<'_>, clock: &ManualClock) {
	let trace = TaskId(10);
	let row = ReportRowId(TaskId(1));
	log.task(clock.now(), trace, task_start(label!("build")))
		.unwrap();
	log.report_waiting(clock.now(), row, label!("api-test"))
		.unwrap();
	clock.advance(Duration::from_secs(84));
	log.report_progress(clock.now(), row, progress_snapshot(1))
		.unwrap();
	log.report_detail(clock.now(), row, progress_detail_block())
		.unwrap();
	clock.advance(Duration::from_secs(1));
	log.report_progress(clock.now(), row, progress_snapshot(2))
		.unwrap();
	log.report_started(clock.now(), row, label!("api-test"))
		.unwrap();
	log.finish_task(
		clock.now(),
		trace,
		task_end(TaskOutcome::Passed, Duration::from_millis(5)),
	)
	.unwrap();
	log.report_log_pointer(clock.now(), row, Path::new("/run/api.log"))
		.unwrap();
	log.report_finished(
		clock.now(),
		row,
		ReportOutcome::Failed,
		Duration::from_millis(7),
	)
	.unwrap();
}

fn progress_report_run(
	mode: Mode,
	config: ReportConfig,
) -> (tempfile::TempDir, PathBuf, String, String) {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((12, 120)));
	let clock = clock();
	let mut log = EventLog::open_report(
		&mut captured.stdio,
		&root,
		header(),
		mode,
		clock.now(),
		DEFAULT_RETENTION,
		config,
	)
	.unwrap();
	emit_progress_report_events(&mut log, &clock);
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let out = captured.out.text().unwrap();
	let err = captured.err.text().unwrap();
	(tmp, run_dir, out, err)
}

#[test]
fn progress_and_detail_live_equals_replay_and_plain_omits_live_rows() {
	let config = ReportConfig::default();
	let (_tty_tmp, tty_dir, tty_live_out, tty_live_err) = progress_report_run(TTY, config);
	let (tty_replay_out, tty_replay_err) = replay(&tty_dir, TTY, config);
	assert_eq!(tty_live_out, tty_replay_out);
	assert_eq!(tty_live_err, tty_replay_err);
	for token in [
		"4.5 tests/s",
		"ETA",
		"1037",
		"patient",
		"database",
		"patient-test",
		"panic-body",
	] {
		assert!(tty_live_out.contains(token), "{token:?}: {tty_live_out:?}");
	}
	let (_plain_tmp, plain_dir, plain_live_out, plain_live_err) =
		progress_report_run(PLAIN, config);
	assert!(
		!plain_live_out.contains("RUN api-test"),
		"{plain_live_out:?}"
	);
	assert!(!plain_live_out.contains("WAIT"), "{plain_live_out:?}");
	assert!(
		plain_live_err.contains("error: patient-test"),
		"{plain_live_err:?}"
	);
	let (plain_replay_out, plain_replay_err) = replay(&plain_dir, PLAIN, config);
	assert_eq!(plain_live_out, plain_replay_out);
	assert_eq!(plain_live_err, plain_replay_err);
	let run_log = fs::read_to_string(plain_dir.join("run.log")).unwrap();
	assert!(!run_log.contains("RUN api-test"), "{run_log:?}");
	assert!(!run_log.contains("WAIT"), "{run_log:?}");
	assert!(run_log.contains("KO api-test 7ms"), "{run_log:?}");
}
