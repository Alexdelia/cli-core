use std::path::Path;
use std::time::Duration;

use clock::ManualClock;

use super::run_input::START;
use crate::event::{ChildLine, TaskOutcome};
use crate::event_log::buffer_capacity::BUFFER_CAPACITY;
use crate::event_log::{RunHeaderInput, TaskEnd};
use crate::label;

pub(crate) const SIZE_POLL_INTERVAL: Duration = Duration::from_millis(50);

pub(crate) fn clock() -> ManualClock {
	ManualClock::at(START)
}

pub(crate) fn header() -> RunHeaderInput {
	RunHeaderInput {
		argv: vec!["demo".to_owned(), "doctor".to_owned()],
		cwd: "/home".to_owned(),
		pid: 4242,
		process: label!("doctor"),
		#[cfg(feature = "report")]
		report_mode: false,
		scope: None,
		version: "0.1.0".to_owned(),
	}
}

pub(crate) fn line(text: &str) -> ChildLine {
	ChildLine::new(text)
}

pub(crate) fn oversized_line() -> ChildLine {
	line(&"x".repeat(BUFFER_CAPACITY))
}

pub(crate) const fn task_end(outcome: TaskOutcome, duration: Duration) -> TaskEnd {
	TaskEnd {
		duration,
		exit: None,
		outcome,
	}
}

pub(crate) fn unwritten_log(run_dir: &Path) -> String {
	format!(
		"cannot write run log in {run_dir}: no storage space, the run goes on without it",
		run_dir = run_dir.display()
	)
}
