#![cfg(feature = "report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::ManualClock;
use clock::{Clock as _, SystemClock};

use crate::console::Mode;
use crate::event::{Notice, ReportRowId, Stream, TaskId, TaskOutcome};
use crate::event_log::{EventLog, follow_report_with, render_report_with};
use crate::label;
use crate::prose;
use crate::report::{
	ReportConfig, ReportDetailBlock, ReportOutcome, ReportProgress, ReportProgressRow, ReportRate,
};
use crate::resource;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, line, task_end};
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::{START, task_start};

fn diagnostic_notice(untouched: bool) -> Notice {
	let fragment = if untouched {
		resource::diagnostic::untouched(Some("b.py"), Some(2), "old")
	} else {
		resource::diagnostic(Some("a.py"), Some(1), "bad")
	};
	Notice::from(prose!("{}", fragment))
}

fn text_notice(name: &str) -> Notice {
	Notice::from(prose!(
		"{}",
		resource::label(crate::Label::parse(name).unwrap())
	))
}

fn emit_opening(log: &mut EventLog<'_>, clock: &ManualClock) {
	let trace = TaskId(10);
	log.task(clock.now(), trace, task_start(label!("build")))
		.unwrap();
	log.output(clock.now(), trace, Stream::Stdout, line("raw child"))
		.unwrap();
	let first = ReportRowId(TaskId(1));
	let second = ReportRowId(TaskId(2));
	log.report_waiting(clock.now(), first, label!("typos"))
		.unwrap();
	log.report_waiting(clock.now(), second, label!("clippy"))
		.unwrap();
	log.report_started(clock.now(), second, label!("clippy"))
		.unwrap();
	clock.advance(Duration::from_millis(1000));
	log.tick(clock.now(), Some(trace)).unwrap();
	log.error(clock.now(), Some(first.0), diagnostic_notice(false))
		.unwrap();
	log.warn(clock.now(), Some(first.0), diagnostic_notice(true))
		.unwrap();
	log.warn(clock.now(), Some(second.0), text_notice("stale"))
		.unwrap();
	log.info(
		clock.now(),
		Some(second.0),
		vec![resource::label(label!("detail"))],
	)
	.unwrap();
	log.report_log_pointer(clock.now(), first, Path::new("/run/typos.log"))
		.unwrap();
}

fn emit_closing(log: &mut EventLog<'_>, clock: &ManualClock) {
	let trace = TaskId(10);
	let first = ReportRowId(TaskId(1));
	let second = ReportRowId(TaskId(2));
	log.report_started(clock.now(), first, label!("typos"))
		.unwrap();
	log.report_finished(
		clock.now(),
		second,
		ReportOutcome::Passed,
		Duration::from_millis(2),
	)
	.unwrap();
	log.finish_task(
		clock.now(),
		trace,
		task_end(TaskOutcome::Passed, Duration::from_millis(5)),
	)
	.unwrap();
	log.report_finished(
		clock.now(),
		first,
		ReportOutcome::Failed,
		Duration::from_millis(4),
	)
	.unwrap();
}

fn emit_report_events(log: &mut EventLog<'_>, clock: &ManualClock) {
	emit_opening(log, clock);
	emit_closing(log, clock);
}

fn report_run(mode: Mode, config: ReportConfig) -> (tempfile::TempDir, PathBuf, String, String) {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((8, 60)));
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
	emit_report_events(&mut log, &clock);
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let out = captured.out.text().unwrap();
	let err = captured.err.text().unwrap();
	(tmp, run_dir, out, err)
}

fn replay(run_dir: &Path, mode: Mode, config: ReportConfig) -> (String, String) {
	let mut replay = captured(None);
	render_report_with(run_dir, &mut replay.stdio, mode, false, config, &|| false).unwrap();
	(replay.out.text().unwrap(), replay.err.text().unwrap())
}

fn verbose_all_config() -> ReportConfig {
	ReportConfig {
		all: true,
		detail_block_limit: 32,
		detail_line_limit: 20,
		diagnostic_limit: 32,
		verbose: true,
	}
}

#[test]
fn tty_report_live_equals_replay_with_verbose_rows_and_notices() {
	let config = verbose_all_config();
	let (_tmp, run_dir, live_out, live_err) = report_run(TTY, config);
	let (replay_out, replay_err) = replay(&run_dir, TTY, config);
	assert_eq!(live_out, replay_out);
	assert_eq!(live_err, replay_err);
	assert!(live_out.contains("WAIT"), "{live_out:?}");
	assert!(live_out.contains("clippy"), "{live_out:?}");
	assert!(!live_out.contains("raw child"), "{live_out:?}");
	let run_log = fs::read_to_string(run_dir.join("run.log")).unwrap();
	assert!(run_log.contains("OK clippy 2ms"), "{run_log:?}");
	assert!(run_log.contains("KO typos 4ms"), "{run_log:?}");
	assert!(!run_log.contains("WAIT"), "{run_log:?}");
	assert!(!run_log.contains("RUN"), "{run_log:?}");
}

#[test]
fn plain_report_live_equals_replay_with_default_hidden_detail() {
	let config = ReportConfig::default();
	let (_tmp, run_dir, live_out, live_err) = report_run(PLAIN, config);
	let (replay_out, replay_err) = replay(&run_dir, PLAIN, config);
	assert_eq!(live_out, replay_out);
	assert_eq!(live_err, replay_err);
	assert!(!live_out.contains("WAIT"), "{live_out:?}");
	assert!(live_out.contains("OK clippy 2ms"), "{live_out:?}");
	assert!(live_out.contains("KO typos 4ms"), "{live_out:?}");
	assert!(live_err.contains("error: a.py:1: bad"), "{live_err:?}");
	assert!(live_err.contains("warning: stale"), "{live_err:?}");
	assert!(!live_err.contains("old"), "{live_err:?}");
	assert!(!live_out.contains("detail"), "{live_out:?}");
	assert!(!live_out.contains("raw child"), "{live_out:?}");
}

#[tokio::test(start_paused = true)]
async fn follow_report_with_renders_report_log_through_report_projection() {
	let config = ReportConfig::default();
	let (_tmp, run_dir, live_out, live_err) = report_run(PLAIN, config);
	let clock = SystemClock::at(START);
	let mut followed = captured(None);
	follow_report_with(&run_dir, &mut followed.stdio, PLAIN, false, config, &clock)
		.await
		.unwrap();
	let followed_out = followed.out.text().unwrap();
	let followed_err = followed.err.text().unwrap();
	let (replay_out, replay_err) = replay(&run_dir, PLAIN, config);
	assert_eq!(followed_out, replay_out);
	assert_eq!(followed_err, replay_err);
	assert_eq!(replay_out, live_out);
	assert_eq!(replay_err, live_err);
}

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
