#![cfg(feature = "report")]

use std::path::Path;
use std::time::Duration;

use app::test_support::sandbox::Sandbox;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::captured_on::captured_on;
use ui::test_support::preset_mode::PLAIN;
use ui::test_support::run_input::START;
use ui::{
	EventLog, Label, Notice, ReportConfig, ReportOutcome, ReportRowId, RunHeaderInput, Stdio,
	TaskId, TaskOutcome, Terminal, label, prose, resource,
};

use super::open_run::{finished_task, started_task};

pub(crate) const DIAGNOSTIC_COUNT: u32 = 40;

fn header() -> RunHeaderInput {
	RunHeaderInput {
		argv: vec!["demo".to_owned()],
		cwd: "/home".to_owned(),
		pid: 7,
		process: label!("check"),
		report_mode: true,
		scope: None,
		version: "0.1.0".to_owned(),
	}
}

pub(crate) fn open_report_log<'stdio>(stdio: &'stdio mut Stdio, root: &Path) -> EventLog<'stdio> {
	EventLog::open_report(
		stdio,
		root,
		header(),
		PLAIN,
		START,
		DEFAULT_RETENTION,
		ReportConfig::default(),
	)
	.unwrap()
}

pub(crate) fn finished_row(
	log: &mut EventLog<'_>,
	id: u32,
	name: &str,
	outcome: ReportOutcome,
	attach: impl FnOnce(&mut EventLog<'_>),
) {
	let row = ReportRowId(TaskId(id));
	log.report_waiting(START, row, Label::parse(name).unwrap())
		.unwrap();
	attach(log);
	log.report_finished(START, row, outcome, Duration::from_millis(5))
		.unwrap();
	log.flush().unwrap();
}

pub(crate) fn report_run(sandbox: &Sandbox) {
	let mut live = captured_on(Terminal::default());
	let mut log = open_report_log(&mut live.stdio, &sandbox.log_root());
	started_task(&mut log, 9, label!("build"));
	finished_task(&mut log, 9, TaskOutcome::Passed);
	finished_row(&mut log, 0, "clippy", ReportOutcome::Cached, |_| {});
	finished_row(&mut log, 1, "typos", ReportOutcome::Failed, |opened| {
		for line in 1..=DIAGNOSTIC_COUNT {
			let failing = resource::diagnostic(Some("a.rs"), Some(line), "bad");
			opened
				.error(START, Some(TaskId(1)), Notice::from(prose!("{}", failing)))
				.unwrap();
		}
		let untouched = resource::diagnostic::untouched(Some("b.rs"), Some(1), "old");
		opened
			.warn(
				START,
				Some(TaskId(1)),
				Notice::from(prose!("{}", untouched)),
			)
			.unwrap();
		opened
			.info(
				START,
				Some(TaskId(1)),
				vec![resource::label(label!("detail"))],
			)
			.unwrap();
	});
	let _outcome = log.finish(START, Duration::from_millis(9)).unwrap();
}
