use std::path::PathBuf;

use super::RunState;
use crate::event::{TaskId, TaskOutcome};
use crate::styled_line::StyledLine;
use crate::test_support::script;
use crate::test_support::shown::plain_list;
use crate::test_support::state_feed::feed;

#[test]
fn tail_keeps_last_line_and_tracks_output() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::resized(3, 40)]);
	feed(&mut state, &[script::started(1, "build")]);
	assert!(
		state
			.task(TaskId(1))
			.is_some_and(|task| task.line_count() == 0)
	);
	for index in 0_u32..4 {
		let line = state.observe(&script::output(1, &format!("l{index}")));
		assert!(line.is_some());
	}
	assert!(
		state
			.task(TaskId(1))
			.is_some_and(|task| task.line_count() == 4)
	);
	assert_eq!(state.tail(TaskId(1)).len(), 2);
	feed(&mut state, &[script::resized(2, 40)]);
	assert_eq!(state.tail(TaskId(1)).len(), 1);
	assert_eq!(state.tail(TaskId(9)), Vec::<&StyledLine>::new());
}

#[test]
fn no_size_state_keeps_no_tail() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::started(1, "build")]);
	for index in 0_u32..10_000 {
		feed(&mut state, &[script::output(1, &format!("l{index}"))]);
	}
	assert_eq!(state.tail(TaskId(1)), Vec::<&StyledLine>::new());
	assert!(
		state
			.task(TaskId(1))
			.is_some_and(|task| task.line_count() == 10_000)
	);
}

#[test]
fn failure_tail_needs_no_task_log_file() {
	let tmp = tempfile::tempdir().unwrap();
	let mut state = RunState::new(tmp.path().join("gone"));
	feed(&mut state, &[script::started(1, "build")]);
	feed(&mut state, &[script::output(1, "a")]);
	let tail = state.failure_tail(TaskId(1));
	assert_eq!((tail.shown(), tail.total()), (1, 1));
	assert_eq!(plain_list(&tail.into_line_list()), ["a"]);
	let unknown = state.failure_tail(TaskId(9));
	assert_eq!((unknown.shown(), unknown.total()), (0, 0));
	assert_eq!(unknown.into_line_list(), Vec::<StyledLine>::new());
}

fn observed_tail(size: Option<(u16, u16)>) -> (Vec<String>, u64, u64) {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::run_started(size)]);
	feed(&mut state, &[script::started(1, "build")]);
	for text in ["x", "", "z", "w"] {
		feed(&mut state, &[script::output(1, text)]);
	}
	let tail = state.failure_tail(TaskId(1));
	let (shown, total) = (tail.shown(), tail.total());
	(plain_list(&tail.into_line_list()), shown, total)
}

#[test]
fn failure_tail_without_size_keeps_every_line() {
	assert_eq!(
		observed_tail(None),
		(
			vec![
				"x".to_owned(),
				String::new(),
				"z".to_owned(),
				"w".to_owned()
			],
			4,
			4
		)
	);
}

#[test]
fn failure_tail_ignores_the_window() {
	assert_eq!(observed_tail(Some((2, 40))), observed_tail(None));
}

#[test]
fn ring_is_freed_after_the_final_line() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::started(1, "build")]);
	feed(&mut state, &[script::started(2, "test")]);
	feed(&mut state, &[script::output(1, "a")]);
	feed(&mut state, &[script::output(2, "b")]);
	feed(&mut state, &[script::finished(1, TaskOutcome::Failed, 1)]);
	let finished = state.failure_tail(TaskId(1));
	assert_eq!(plain_list(&finished.into_line_list()), ["a"]);
	feed(&mut state, &[script::info()]);
	let freed = state.failure_tail(TaskId(1));
	assert_eq!((freed.shown(), freed.total()), (0, 1));
	assert_eq!(freed.into_line_list(), Vec::<StyledLine>::new());
	assert_eq!(
		plain_list(&state.failure_tail(TaskId(2)).into_line_list()),
		["b"]
	);
}
