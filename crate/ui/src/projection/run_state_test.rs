use std::path::{Path, PathBuf};
use std::time::Duration;

use super::RunState;
use crate::event::{Event, TaskId, TaskOutcome, TerminalSize};
use crate::test_support::script;
use crate::test_support::state_feed::feed;

#[test]
fn running_list_keeps_start_order_and_drops_finished() {
	let mut state = RunState::new(PathBuf::from("/run"));
	for record in [
		script::started(3, "a"),
		script::started(1, "b"),
		script::started(2, "c"),
		script::finished(1, TaskOutcome::Passed, 1),
	] {
		feed(&mut state, &[record]);
	}
	assert_eq!(state.running_list(), [TaskId(3), TaskId(2)]);
	assert!(state.task(TaskId(1)).is_some());
}

#[test]
fn elapsed_runs_from_the_start_record_to_the_latest_record() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(
		&mut state,
		&[script::timed(100, script::started(1, "build"))],
	);
	assert_eq!(state.elapsed(TaskId(1)), Duration::ZERO);
	feed(&mut state, &[script::timed(1350, script::run_tick())]);
	assert_eq!(state.elapsed(TaskId(1)), Duration::from_millis(1250));
	feed(&mut state, &[script::timed(50, script::run_tick())]);
	assert_eq!(state.elapsed(TaskId(1)), Duration::ZERO);
	assert_eq!(state.elapsed(TaskId(9)), Duration::ZERO);
}

#[test]
fn size_follows_header_and_resize() {
	let mut state = RunState::new(PathBuf::from("/run"));
	assert_eq!(state.size(), None);
	feed(&mut state, &[script::resized(5, 70)]);
	assert_eq!(state.size(), Some(TerminalSize { rows: 5, cols: 70 }));
}

#[test]
fn window_height_follows_size() {
	let mut state = RunState::new(PathBuf::from("/run"));
	assert_eq!(state.window_height(), None);
	feed(&mut state, &[script::run_started(Some((1, 4)))]);
	assert_eq!(state.window_height(), Some(0));
	feed(&mut state, &[script::resized(10, 40)]);
	assert_eq!(state.window_height(), Some(9));
	feed(&mut state, &[script::run_started(None)]);
	assert_eq!(state.window_height(), None);
}

#[test]
fn written_log_path_is_known_once_a_line_is_out() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(
		&mut state,
		&[script::started(1, "build"), script::started(2, "build")],
	);
	assert_eq!(state.written_log_path(TaskId(2)), None);
	feed(&mut state, &[script::output(2, "x")]);
	assert_eq!(
		state.written_log_path(TaskId(2)),
		Some(Path::new("/run/build-2.log"))
	);
	assert_eq!(state.written_log_path(TaskId(1)), None);
	assert_eq!(state.written_log_path(TaskId(9)), None);
}

#[test]
fn unrelated_event_observes_nothing() {
	let mut state = RunState::new(PathBuf::from("/run"));
	assert!(state.observe(&script::info()).is_none());
	assert!(
		state
			.observe(&script::finished(1, TaskOutcome::Passed, 1))
			.is_none()
	);
	let no_id = script::at(None, Event::Info(Vec::new()));
	assert!(state.observe(&no_id).is_none());
	assert!(state.observe(&script::output(5, "x")).is_none());
}

#[test]
fn lost_log_keeps_its_name_and_is_pointed_to_no_more() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::started(1, "build")]);
	let path = Path::new("/run/build.log");
	assert_eq!(state.log_path(TaskId(1)), Some(path));
	for id in [1, 2] {
		state.lose_log(TaskId(id));
	}
	assert_eq!(state.log_path(TaskId(1)), None);
	assert_eq!(state.task(TaskId(1)).unwrap().log_path(), path);
}
