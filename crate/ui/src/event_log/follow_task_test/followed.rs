use std::num::NonZeroU16;
use std::path::Path;
use std::time::Duration;

use clock::SystemClock;
use jiff::Timestamp;

use crate::event::{ChildExit, FollowEnd, Record, TaskOutcome};
use crate::event_log::RenderError;
use crate::event_log::follow_task::follow_task;
use crate::test_support::captured::captured;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::run_input::START;
use crate::test_support::screen::{SCROLLBACK_ROW_COUNT, expand_tab, visible};
use crate::test_support::script;

pub(super) const PREFIX: &str = "build-api";
pub(super) const STEP: Duration = Duration::from_secs(1);
pub(super) const SLICE: Duration = Duration::from_millis(100);
pub(super) const ROW_COUNT: u16 = 6;
pub(super) const COL_COUNT: u16 = 40;
pub(super) const START_LINE: &str = "RUN  build-api-cargo";

pub(super) fn running_line(elapsed: &str) -> String {
	format!("{START_LINE}    {elapsed}")
}

pub(super) async fn followed(
	dir: &Path,
	started: Timestamp,
	clock: &SystemClock,
	released: &(dyn Fn() -> bool + Sync),
) -> (Result<FollowEnd, RenderError>, String, String) {
	let mut follow = captured(None);
	let end = follow_task(
		dir,
		PREFIX,
		started,
		&mut follow.stdio,
		PLAIN,
		clock,
		released,
	)
	.await;
	(end, follow.out.text().unwrap(), follow.err.text().unwrap())
}

pub(super) async fn followed_on_terminal(
	dir: &Path,
	released: &(dyn Fn() -> bool + Sync),
) -> (FollowEnd, String) {
	let clock = SystemClock::at(START);
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	let end = follow_task(
		dir,
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut follow.stdio,
		TTY,
		&clock,
		released,
	)
	.await
	.unwrap();
	(end, follow.out.text().unwrap())
}

pub(super) fn screen(text: &str) -> vt100::Parser {
	let mut parser = vt100::Parser::new(
		NonZeroU16::new(ROW_COUNT).unwrap(),
		NonZeroU16::new(COL_COUNT).unwrap(),
		SCROLLBACK_ROW_COUNT,
	);
	parser.process(text.as_bytes());
	parser
}

pub(super) fn shown(text: &str) -> Vec<String> {
	visible(&screen(text))
}

pub(super) fn finished_line(duration: &str) -> String {
	expand_tab(&format!("OK   build-api-cargo\t{duration}"))
}

pub(super) fn task_opening() -> Vec<Record> {
	vec![
		script::run_started(None),
		script::started(1, "build-api-cargo"),
	]
}

pub(super) fn timed_output(millisecond: i64, text: &str) -> Record {
	script::timed(millisecond, script::output(1, text))
}

pub(super) fn timed_end() -> Vec<Record> {
	vec![
		script::timed(
			900,
			script::exited(1, TaskOutcome::Passed, 340, ChildExit::Code(0)),
		),
		script::summary(TaskOutcome::Passed, 1, 1, 400),
	]
}

pub(super) fn opening() -> Vec<Record> {
	vec![
		script::run_started(None),
		script::started(0, "fetch"),
		script::output(0, "fetched"),
		script::finished(0, TaskOutcome::Passed, 10),
		script::started(1, "build-api-cargo"),
		script::output(1, "compiling"),
		script::started(2, "build-apis-cargo"),
	]
}
