#![cfg(feature = "report")]

use std::fs;
use std::path::Path;
use std::time::Duration;

use clock::Clock as _;

use crate::event::{TaskId, TerminalSize};
use crate::event_log::{EventLog, render_run, render_run_with};
use crate::label;
use crate::report::{ReportConfig, ReportOutcome};
use crate::run_dir::DEFAULT_RETENTION;
use crate::run_file_name::EVENT_FILE_NAME;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header};
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::report_log::{finish_row, open_report, replay, waiting_row};
use crate::test_support::run_input::task_start;
use crate::test_support::screen::history_in;

const SCREEN: TerminalSize = TerminalSize { cols: 60, rows: 8 };

fn keep_event_file(log: &mut EventLog<'_>, killed_dir: &Path) {
	log.flush().unwrap();
	let _byte_count = fs::copy(
		log.run_dir().join(EVENT_FILE_NAME),
		killed_dir.join(EVENT_FILE_NAME),
	)
	.unwrap();
}

fn killed_report_run(killed_dir: &Path) {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((8, 60)));
	let at = clock().now();
	let mut log = open_report(&mut captured.stdio, &root);
	let typos = waiting_row(&mut log, at, 0, label!("typos"));
	finish_row(
		&mut log,
		at,
		typos,
		ReportOutcome::Passed,
		Duration::from_millis(3),
	);
	let _clippy = waiting_row(&mut log, at, 1, label!("clippy"));
	let policy = waiting_row(&mut log, at, 2, label!("policy"));
	log.report_started(at, policy, label!("policy")).unwrap();
	keep_event_file(&mut log, killed_dir);
}

fn killed_standard_run(killed_dir: &Path) {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((8, 60)));
	let at = clock().now();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		at,
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.task(at, TaskId(0), task_start(label!("build")))
		.unwrap();
	keep_event_file(&mut log, killed_dir);
}

#[test]
fn killed_report_run_leaves_no_live_row_and_a_free_line_for_the_shell() {
	let killed_dir = tempfile::tempdir().unwrap();
	killed_report_run(killed_dir.path());
	let (out, err) = replay(killed_dir.path(), TTY, ReportConfig::default());
	assert!(out.contains("clippy"), "{out:?}");
	let prompted = [out.as_bytes(), b"$"].concat();
	assert_eq!(
		history_in(SCREEN, &prompted).unwrap(),
		["OK typos 3ms", "$"]
	);
	assert_eq!(err, "");
}

#[test]
fn killed_standard_run_is_replayed_as_without_report_dispatch() {
	let killed_dir = tempfile::tempdir().unwrap();
	killed_standard_run(killed_dir.path());
	let mut legacy = captured(None);
	render_run(killed_dir.path(), &mut legacy.stdio, TTY, false, &|| false).unwrap();
	let mut dispatch = captured(None);
	render_run_with(
		killed_dir.path(),
		&mut dispatch.stdio,
		TTY,
		false,
		ReportConfig::default(),
		&|| false,
	)
	.unwrap();
	let shown = dispatch.out.text().unwrap();
	assert!(shown.contains("build"), "{shown:?}");
	assert_eq!(shown, legacy.out.text().unwrap());
}
