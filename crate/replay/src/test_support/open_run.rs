use std::path::Path;
use std::time::Duration;

use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::preset_mode::PLAIN;
use ui::test_support::run_input::START;
use ui::{EventLog, Label, RunHeaderInput, Stdio, TaskEnd, TaskId, TaskOutcome, TaskStart, label};

fn header() -> RunHeaderInput {
	RunHeaderInput {
		argv: vec!["demo".to_owned()],
		cwd: "/home".to_owned(),
		pid: 7,
		process: label!("build"),
		#[cfg(feature = "report")]
		report_mode: false,
		scope: None,
		version: "0.1.0".to_owned(),
	}
}

pub(crate) fn open_log<'stdio>(stdio: &'stdio mut Stdio, root: &Path) -> EventLog<'stdio> {
	EventLog::open(stdio, root, header(), PLAIN, START, DEFAULT_RETENTION).unwrap()
}

pub(crate) fn started_task(log: &mut EventLog<'_>, id: u32, label: Label) {
	let start = TaskStart {
		command: None,
		invocation: None,
		label,
	};
	log.task(START, TaskId(id), start).unwrap();
}

pub(crate) fn finished_task(log: &mut EventLog<'_>, id: u32, outcome: TaskOutcome) {
	let end = TaskEnd {
		duration: Duration::ZERO,
		exit: None,
		outcome,
	};
	log.finish_task(START, TaskId(id), end).unwrap();
}

pub(crate) fn passed_task(log: &mut EventLog<'_>, id: u32, name: &str) {
	started_task(log, id, Label::parse(name).unwrap());
	finished_task(log, id, TaskOutcome::Passed);
	log.flush().unwrap();
}
