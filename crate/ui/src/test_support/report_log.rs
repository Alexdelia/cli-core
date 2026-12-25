#![cfg(feature = "report")]

use crate::console::{Mode, Stdio};
use crate::event::{ReportRowId, TaskId};
use crate::event_log::{EventLog, render_report_with};
use crate::report::{ReportConfig, ReportOutcome};
use crate::resource::Label;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header};
use crate::test_support::preset_mode::PLAIN;
use clock::Clock as _;
use jiff::Timestamp;
use std::path::Path;
use std::time::Duration;

pub(crate) fn open_report<'stdio>(stdio: &'stdio mut Stdio, root: &Path) -> EventLog<'stdio> {
	open_report_with(stdio, root, ReportConfig::default())
}

pub(crate) fn open_report_with<'stdio>(
	stdio: &'stdio mut Stdio,
	root: &Path,
	config: ReportConfig,
) -> EventLog<'stdio> {
	open_report_in(stdio, root, PLAIN, config)
}

pub(crate) fn open_report_in<'stdio>(
	stdio: &'stdio mut Stdio,
	root: &Path,
	mode: Mode,
	config: ReportConfig,
) -> EventLog<'stdio> {
	EventLog::open_report(
		stdio,
		root,
		header(),
		mode,
		clock().now(),
		DEFAULT_RETENTION,
		config,
	)
	.unwrap()
}

pub(crate) fn waiting_row(
	log: &mut EventLog<'_>,
	at: Timestamp,
	index: u32,
	label: Label,
) -> ReportRowId {
	let id = ReportRowId(TaskId(index));
	log.report_waiting(at, id, label).unwrap();
	id
}

pub(crate) fn finish_row(
	log: &mut EventLog<'_>,
	at: Timestamp,
	id: ReportRowId,
	outcome: ReportOutcome,
	duration: Duration,
) {
	log.report_finished(at, id, outcome, duration).unwrap();
}

pub(crate) fn replay(run_dir: &Path, mode: Mode, config: ReportConfig) -> (String, String) {
	let mut replay = captured(None);
	render_report_with(run_dir, &mut replay.stdio, mode, false, config, &|| false).unwrap();
	(replay.out.text().unwrap(), replay.err.text().unwrap())
}
