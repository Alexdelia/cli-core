use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use jiff::{SignedDuration, Timestamp};

use super::filtered::{filter, filter_into, shown};
use crate::core_theme::THEME;
use crate::event::{Record, TaskId, TaskOutcome, TerminalSize};
use crate::glyph::GlyphMode;
use crate::projection::followed_end::FollowedEnd;
use crate::projection::task_filter::TaskFilter;
use crate::projection::{Frame, Projection, RunState, Sink, Tty};
use crate::styled_line::StyledLine;
use crate::test_support::script;
use crate::test_support::solo::Solo;

const ABANDONED: &str = "abandoned";
const ERASED: &str = "erased";
const SIZE: TerminalSize = TerminalSize { cols: 40, rows: 6 };

#[derive(Debug)]
struct Marking;

impl Projection for Marking {
	fn abandon(&mut self) -> Frame {
		Frame(vec![(Sink::Stdout, ABANDONED.to_owned())])
	}

	fn apply(&mut self, _: &RunState, _: &Record, _: Option<&StyledLine>) -> Frame {
		Frame::default()
	}

	fn erase_live(&mut self) -> Frame {
		Frame(vec![(Sink::Stdout, ERASED.to_owned())])
	}
}

#[derive(Debug, PartialEq, Eq)]
struct Seen {
	running_list: Vec<TaskId>,
	size: Option<TerminalSize>,
	task: Option<TaskId>,
}

#[derive(Debug)]
struct Recording(Arc<Mutex<Vec<Seen>>>);

impl Projection for Recording {
	fn apply(&mut self, state: &RunState, record: &Record, _: Option<&StyledLine>) -> Frame {
		self.0.lock().unwrap().push(Seen {
			running_list: state.running_list().to_vec(),
			size: state.size(),
			task: record.task,
		});
		Frame::default()
	}
}

fn recording(windowed: bool) -> (Solo<TaskFilter>, Arc<Mutex<Vec<Seen>>>) {
	let seen = Arc::new(Mutex::new(Vec::new()));
	let (filter, _end) = filter_into(
		Timestamp::UNIX_EPOCH,
		windowed,
		Box::new(Recording(Arc::clone(&seen))),
	);
	(filter, seen)
}

fn seen(task: u32, size: Option<TerminalSize>, running_list: &[u32]) -> Seen {
	Seen {
		running_list: running_list.iter().copied().map(TaskId).collect(),
		size,
		task: Some(TaskId(task)),
	}
}

fn ok(label: &str) -> (Sink, String) {
	(Sink::Stdout, format!("OK {label} 1ms\n"))
}

#[test]
fn filter_forwards_every_record_of_a_followed_task_over_its_own_view() {
	let (mut filter, seen_list) = recording(true);
	let _frame = filter.resize(Some(SIZE));
	let _shown = shown(
		&mut filter,
		&[
			script::run_started(Some((3, 20))),
			script::started(2, "fetch"),
			script::started(1, "build-api-cargo"),
			script::resized(4, 30),
			script::tick(1),
			script::tick(2),
			script::output(1, "compiling"),
			script::output(2, "fetching"),
			script::partial(1, "1/8"),
			script::partial(2, "2/8"),
			script::finished(1, TaskOutcome::Passed, 1),
		],
	);
	let size = Some(SIZE);
	assert_eq!(
		*seen_list.lock().unwrap(),
		[
			seen(1, size, &[1]),
			seen(1, size, &[1]),
			seen(1, size, &[1]),
			seen(1, size, &[1]),
			seen(1, size, &[]),
		]
	);
}

#[test]
fn filter_forwards_a_run_tick_and_no_other_run_record() {
	let (mut filter, seen_list) = recording(true);
	let _shown = shown(
		&mut filter,
		&[
			script::started(1, "build-api-cargo"),
			script::run_tick(),
			script::info(),
		],
	);
	let run_tick = Seen {
		running_list: vec![TaskId(1)],
		size: None,
		task: None,
	};
	assert_eq!(*seen_list.lock().unwrap(), [seen(1, None, &[1]), run_tick]);
}

#[test]
fn run_tick_advances_the_followed_elapsed() {
	let (mut filter, _end) = filter_into(
		Timestamp::UNIX_EPOCH,
		true,
		Box::new(Tty::new(&THEME, GlyphMode::Ascii, false)),
	);
	let _frame = filter.resize(Some(SIZE));
	let drawn: String = shown(
		&mut filter,
		&[
			script::started(1, "build-api-cargo"),
			script::timed(1250, script::run_tick()),
		],
	)
	.into_iter()
	.map(|(_, text)| text)
	.collect();
	assert!(drawn.ends_with("build-api-cargo\t1s\x1b[?7h"), "{drawn:?}");
}

#[test]
fn filter_view_has_no_size_off_a_window() {
	let (mut filter, seen_list) = recording(false);
	let _frame = filter.resize(Some(SIZE));
	let _shown = shown(&mut filter, &[script::started(1, "build-api-cargo")]);
	assert_eq!(*seen_list.lock().unwrap(), [seen(1, None, &[1])]);
}

#[test]
fn filter_keeps_the_group_and_its_exact_label() {
	let (mut filter, _end) = filter(Timestamp::UNIX_EPOCH);
	let record_list = [
		script::started(1, "build-api"),
		script::started(2, "build-api-cargo"),
		script::started(3, "build-apis"),
		script::started(4, "fetch"),
		script::finished(1, TaskOutcome::Passed, 1),
		script::finished(2, TaskOutcome::Passed, 1),
		script::finished(3, TaskOutcome::Passed, 1),
		script::finished(4, TaskOutcome::Passed, 1),
		script::finished(9, TaskOutcome::Passed, 1),
	];
	assert_eq!(
		shown(&mut filter, &record_list),
		[ok("build-api"), ok("build-api-cargo")]
	);
}

#[test]
fn filter_drops_what_belongs_to_no_task() {
	let (mut filter, _end) = filter(Timestamp::UNIX_EPOCH);
	for record in [
		script::run_started(None),
		script::info(),
		script::warn("careful"),
		script::error("broken"),
		script::summary(TaskOutcome::Passed, 1, 1, 10),
	] {
		assert_eq!(filter.apply(&record), Frame::default());
	}
}

#[test]
fn filter_drops_a_task_started_before_its_start() {
	let started = Timestamp::UNIX_EPOCH
		.checked_add(SignedDuration::from_secs(1))
		.unwrap();
	let (mut filter, _end) = filter(started);
	let record_list = [
		script::started(1, "build-api-cargo"),
		script::timed(1000, script::started(2, "build-api-cargo")),
		script::finished(1, TaskOutcome::Passed, 1),
		script::finished(2, TaskOutcome::Passed, 1),
	];
	assert_eq!(shown(&mut filter, &record_list), [ok("build-api-cargo")]);
}

#[test]
fn filter_forwards_abandon_and_erase_live() {
	let mut filter = TaskFilter::new(
		"build-api",
		Timestamp::UNIX_EPOCH,
		PathBuf::from("/run"),
		true,
		Box::new(Marking),
		FollowedEnd::default(),
	);
	let mut state = RunState::new(PathBuf::from("/run"));
	let started = script::started(1, "build-api-cargo");
	let _line = state.observe(&started);
	assert_eq!(filter.apply(&state, &started, None), Frame::default());
	assert_eq!(
		filter.abandon(),
		Frame(vec![(Sink::Stdout, ABANDONED.to_owned())])
	);
	assert_eq!(
		filter.erase_live(),
		Frame(vec![(Sink::Stdout, ERASED.to_owned())])
	);
}

#[test]
fn task_filter_debug_names_its_group_without_the_inner_projection() {
	let filter = TaskFilter::new(
		"build-api",
		Timestamp::UNIX_EPOCH,
		PathBuf::from("/run"),
		true,
		Box::new(Marking),
		FollowedEnd::default(),
	);
	let text = format!("{filter:?}");
	assert!(
		text.starts_with("TaskFilter { group: TaskGroup { label_prefix: \"build-api\""),
		"{text}"
	);
	assert!(text.ends_with("windowed: true, .. }"), "{text}");
}
