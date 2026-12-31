use std::io;

use app::test_support::sandbox::Sandbox;
use ui::test_support::run_input::START;
use ui::{Event, Label, Record, RunHeader, RunScope, SCHEMA, TaskOutcome, encode};

pub(crate) const FINISHED: bool = true;
pub(crate) const UNFINISHED: bool = false;

fn record(seq: u64, event: Event) -> Record {
	Record {
		at: START,
		event,
		seq,
		task: None,
	}
}

fn header(process: Label, scope_path: Option<&str>) -> RunHeader {
	RunHeader {
		argv: Vec::new(),
		cwd: "/".to_owned(),
		pid: 1,
		process,
		#[cfg(feature = "report")]
		report_mode: false,
		schema: SCHEMA,
		scope: scope_path.map(|path| RunScope {
			label: "scope".to_owned(),
			path: path.to_owned(),
		}),
		size: None,
		version: "0".to_owned(),
	}
}

pub(crate) fn recorded(
	sandbox: &Sandbox,
	name: &str,
	process: Label,
	scope_path: Option<&str>,
	finished: bool,
) -> io::Result<()> {
	let mut text = encode(&record(0, Event::RunStarted(header(process, scope_path))));
	text.push('\n');
	if finished {
		let summary = Event::Summary {
			cached: None,
			failed: None,
			duration_ms: 250,
			outcome: TaskOutcome::Passed,
			passed: 1,
			skipped: None,
			total: 1,
			waiting: 0,
		};
		text.push_str(&encode(&record(1, summary)));
		text.push('\n');
	}
	sandbox.recorded_run(name, &text).map(drop)
}
