use std::path::{Path, PathBuf};

use super::RunState;
use crate::event::TaskId;
use crate::test_support::script;
use crate::test_support::state_feed::feed;

#[test]
fn log_name_is_first_free() {
	let mut state = RunState::new(PathBuf::from("/run"));
	for record in [
		script::started(1, "build"),
		script::started(5, "build"),
		script::started(6, "test"),
		script::started(7, "build-2"),
		script::started(8, "build"),
	] {
		feed(&mut state, &[record]);
	}
	let expected = [
		(1, "build.log"),
		(5, "build-2.log"),
		(6, "test.log"),
		(7, "build-2-2.log"),
		(8, "build-3.log"),
	];
	for (id, name) in expected {
		assert_eq!(
			state.log_path(TaskId(id)),
			Some(Path::new("/run").join(name).as_path())
		);
	}
}

#[test]
fn log_name_skips_a_name_taken_by_another_label() {
	let mut state = RunState::new(PathBuf::from("/run"));
	for record in [
		script::started(1, "build-3"),
		script::started(2, "build"),
		script::started(3, "build"),
		script::started(4, "build"),
		script::started(5, "build"),
	] {
		feed(&mut state, &[record]);
	}
	let expected = [
		(1, "build-3.log"),
		(2, "build.log"),
		(3, "build-2.log"),
		(4, "build-4.log"),
		(5, "build-5.log"),
	];
	for (id, name) in expected {
		assert_eq!(
			state.log_path(TaskId(id)),
			Some(Path::new("/run").join(name).as_path())
		);
	}
}

#[test]
fn task_labelled_run_does_not_take_the_run_log() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::started(1, "run")]);
	assert_eq!(state.log_path(TaskId(1)), Some(Path::new("/run/run-2.log")));
}
