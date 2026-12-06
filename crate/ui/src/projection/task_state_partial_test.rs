use std::path::PathBuf;

use super::RunState;
use crate::core_theme::THEME;
use crate::event::{ChildLine, Event, Stream, TaskId, TaskOutcome};
use crate::glyph::GlyphMode;
use crate::serializer::{Ansi, Serializer as _};
use crate::styled_line::StyledLine;
use crate::test_support::script;
use crate::test_support::shown::{plain_line, plain_list};
use crate::test_support::state_feed::feed;

fn drawn(state: &mut RunState, id: u32, stream: Stream, text: &str) -> String {
	let record = script::at(
		Some(id),
		Event::TaskOutput {
			line: ChildLine::new(text),
			stream,
		},
	);
	Ansi::new(&THEME, GlyphMode::Ascii, true).line(&state.observe(&record).unwrap())
}

#[test]
fn carried_style_is_per_task_and_stream() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::started(1, "build")]);
	feed(&mut state, &[script::started(2, "test")]);
	assert_eq!(
		drawn(&mut state, 1, Stream::Stdout, "\x1b[31mred"),
		"\x1b[31mred\x1b[0m"
	);
	assert_eq!(drawn(&mut state, 1, Stream::Stderr, "err"), "err");
	assert_eq!(drawn(&mut state, 2, Stream::Stdout, "other"), "other");
	assert_eq!(
		drawn(&mut state, 1, Stream::Stdout, "next"),
		"\x1b[31mnext\x1b[0m"
	);
}

#[test]
fn carried_style_ends_with_its_task() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::started(1, "build")]);
	let _text = drawn(&mut state, 1, Stream::Stdout, "\x1b[31mred");
	feed(&mut state, &[script::finished(1, TaskOutcome::Passed, 1)]);
	assert_eq!(drawn(&mut state, 1, Stream::Stdout, "late"), "late");
}

fn partial_plain_list(state: &RunState, id: u32) -> Vec<String> {
	state
		.partial_list(TaskId(id))
		.into_iter()
		.map(plain_line)
		.collect()
}

fn windowed_build() -> RunState {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::run_started(Some((5, 40)))]);
	feed(&mut state, &[script::started(1, "build")]);
	state
}

#[test]
fn partial_list_puts_stdout_before_stderr() {
	let mut state = windowed_build();
	assert!(
		state
			.observe(&script::partial_on(1, Stream::Stderr, b"err 1/8"))
			.is_none()
	);
	feed(&mut state, &[script::partial(1, "out 1/8")]);
	assert_eq!(partial_plain_list(&state, 1), ["out 1/8", "err 1/8"]);
	assert_eq!(state.partial_list(TaskId(9)), Vec::<&StyledLine>::new());
}

#[test]
fn partial_cleared_by_its_own_stream_output() {
	let mut state = windowed_build();
	feed(&mut state, &[script::partial(1, "out 1/8")]);
	feed(
		&mut state,
		&[script::partial_on(1, Stream::Stderr, b"err 1/8")],
	);
	feed(&mut state, &[script::output(1, "done")]);
	assert_eq!(partial_plain_list(&state, 1), ["err 1/8"]);
	assert_eq!(
		plain_list(&state.failure_tail(TaskId(1)).into_line_list()),
		["done"]
	);
}

#[test]
fn partial_without_visible_text_clears_it() {
	let mut state = windowed_build();
	feed(&mut state, &[script::partial(1, "1/8")]);
	feed(
		&mut state,
		&[script::partial_on(1, Stream::Stdout, b"\x1b[K  ")],
	);
	assert_eq!(state.partial_list(TaskId(1)), Vec::<&StyledLine>::new());
}

#[test]
fn partial_cleared_when_its_task_finishes() {
	let mut state = windowed_build();
	feed(&mut state, &[script::partial(1, "1/8")]);
	feed(&mut state, &[script::finished(1, TaskOutcome::Passed, 1)]);
	assert_eq!(state.partial_list(TaskId(1)), Vec::<&StyledLine>::new());
}

#[test]
fn partial_kept_only_with_a_size() {
	let mut state = RunState::new(PathBuf::from("/run"));
	feed(&mut state, &[script::started(1, "build")]);
	feed(&mut state, &[script::partial(1, "1/8")]);
	feed(&mut state, &[script::partial(9, "stray")]);
	feed(&mut state, &[script::resized(5, 40)]);
	assert_eq!(state.partial_list(TaskId(1)), Vec::<&StyledLine>::new());
	feed(&mut state, &[script::partial(1, "2/8")]);
	assert_eq!(partial_plain_list(&state, 1), ["2/8"]);
	feed(&mut state, &[script::run_started(None)]);
	assert_eq!(state.partial_list(TaskId(1)), Vec::<&StyledLine>::new());
}

#[test]
fn partial_ignored_unless_its_task_runs() {
	let mut state = windowed_build();
	feed(&mut state, &[script::finished(1, TaskOutcome::Passed, 1)]);
	feed(&mut state, &[script::partial(1, "late 1/8")]);
	feed(&mut state, &[script::partial(9, "stray 1/8")]);
	assert_eq!(state.partial_list(TaskId(1)), Vec::<&StyledLine>::new());
	assert_eq!(state.partial_list(TaskId(9)), Vec::<&StyledLine>::new());
	assert!(!state.shows_partial(TaskId(1)));
	assert!(!state.shows_partial(TaskId(9)));
}

#[test]
fn partial_starts_from_carried_style_and_never_updates_it() {
	let mut state = windowed_build();
	let _text = drawn(&mut state, 1, Stream::Stdout, "\x1b[31mred");
	feed(&mut state, &[script::partial(1, "1/8\x1b[32m")]);
	let ansi = Ansi::new(&THEME, GlyphMode::Ascii, true);
	let partial: Vec<String> = state
		.partial_list(TaskId(1))
		.into_iter()
		.map(|line| ansi.line(line))
		.collect();
	assert_eq!(partial, ["\x1b[31m1/8\x1b[0m"]);
	assert_eq!(
		drawn(&mut state, 1, Stream::Stdout, "next"),
		"\x1b[31mnext\x1b[0m"
	);
}
