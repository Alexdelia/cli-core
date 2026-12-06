use std::iter;
use std::path::PathBuf;

use super::live_region::live_line_list;
use crate::core_theme::THEME;
use crate::event::{Record, TaskOutcome};
use crate::glyph::GlyphMode;
use crate::projection::RunState;
use crate::serializer::Ansi;
use crate::test_support::script;

fn live(record_list: &[Record]) -> Vec<String> {
	let mut state = RunState::new(PathBuf::from("/run"));
	for record in record_list {
		let _line = state.observe(record);
	}
	live_line_list(&state, &Ansi::new(&THEME, GlyphMode::Ascii, true))
}

fn start_line(name: &str) -> String {
	format!(
		"\x1b[36m\x1b[2m\x1b[3mRUN\x1b[0m  \x1b[35m\x1b[2m\x1b[3m{name}\x1b[0m\t\x1b[34m\x1b[2m\x1b[3m0s\x1b[0m"
	)
}

#[test]
fn nothing_running_is_empty() {
	assert_eq!(
		live(&[script::run_started(Some((5, 80)))]),
		Vec::<String>::new()
	);
	assert_eq!(
		live(&[
			script::started(1, "build"),
			script::finished(1, TaskOutcome::Passed, 1),
		]),
		Vec::<String>::new()
	);
}

#[test]
fn unknown_size_shows_the_start_line_only() {
	let long = "x".repeat(300);
	let mut record_list = vec![script::started(1, "build")];
	record_list.extend(iter::repeat_with(|| script::output(1, &long)).take(40));
	assert_eq!(live(&record_list), [start_line("build")]);
}

#[test]
fn start_line_then_window_per_task_in_start_order() {
	let record_list = [
		script::run_started(Some((5, 80))),
		script::started(2, "beta"),
		script::started(1, "alpha"),
		script::output(1, "a1"),
		script::output(2, "b1"),
		script::output(2, "b2"),
		script::output(2, "b3"),
	];
	assert_eq!(
		live(&record_list),
		[
			start_line("beta"),
			"b3".to_owned(),
			start_line("alpha"),
			"a1".to_owned()
		]
	);
}

#[test]
fn region_taller_than_terminal_keeps_bottom_row() {
	let record_list = [
		script::run_started(Some((2, 80))),
		script::started(1, "alpha"),
		script::started(2, "beta"),
		script::started(3, "gamma"),
		script::output(1, "a1"),
	];
	assert_eq!(
		live(&record_list),
		[start_line("beta"), start_line("gamma")]
	);
}
