#![cfg(feature = "report")]

use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::{Clock as _, SystemClock};

use crate::event::TaskOutcome;
use crate::event_log::{
	EventLog, follow_report, follow_report_with, render_report, render_report_with, render_run,
	render_run_with,
};
use crate::label;
use crate::report::ReportConfig;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, task_end};
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::{START, task_start};

fn legacy_run(root: &Path) -> PathBuf {
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = crate::TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Passed, Duration::from_millis(5)),
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	run_dir
}

#[test]
fn dispatch_with_legacy_log_equals_render_report() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let run_dir = legacy_run(&root);
	let mut legacy = captured(None);
	render_report(&run_dir, &mut legacy.stdio, PLAIN, false, &|| false).unwrap();
	let mut dispatch = captured(None);
	render_report_with(
		&run_dir,
		&mut dispatch.stdio,
		PLAIN,
		false,
		ReportConfig::default(),
		&|| false,
	)
	.unwrap();
	assert_eq!(dispatch.out.text().unwrap(), legacy.out.text().unwrap());
	assert_eq!(dispatch.err.text().unwrap(), legacy.err.text().unwrap());
}

#[test]
fn replay_dispatch_with_legacy_log_equals_render_run() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let run_dir = legacy_run(&root);
	for mode in [PLAIN, TTY] {
		let mut legacy = captured(None);
		render_run(&run_dir, &mut legacy.stdio, mode, false, &|| false).unwrap();
		let mut dispatch = captured(None);
		render_run_with(
			&run_dir,
			&mut dispatch.stdio,
			mode,
			false,
			ReportConfig::default(),
			&|| false,
		)
		.unwrap();
		assert_eq!(dispatch.out.text().unwrap(), legacy.out.text().unwrap());
		assert_eq!(dispatch.err.text().unwrap(), legacy.err.text().unwrap());
	}
}

#[tokio::test(start_paused = true)]
async fn follow_report_with_legacy_log_equals_follow_report() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let run_dir = legacy_run(&root);
	let clock = SystemClock::at(START);
	let mut legacy = captured(None);
	follow_report(&run_dir, &mut legacy.stdio, PLAIN, false, &clock)
		.await
		.unwrap();
	let mut dispatch = captured(None);
	follow_report_with(
		&run_dir,
		&mut dispatch.stdio,
		PLAIN,
		false,
		ReportConfig::default(),
		&clock,
	)
	.await
	.unwrap();
	assert_eq!(dispatch.out.text().unwrap(), legacy.out.text().unwrap());
	assert_eq!(dispatch.err.text().unwrap(), legacy.err.text().unwrap());
}
