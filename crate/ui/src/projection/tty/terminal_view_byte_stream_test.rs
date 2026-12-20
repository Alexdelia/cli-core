use super::Tty;
use crate::core_theme::THEME;
use crate::event::{Record, TaskOutcome};
use crate::glyph::GlyphMode;
use crate::label;
use crate::layout::{self, LineShape, RunCount};
use crate::projection::{Append, Frame, Sink};
use crate::serializer::{Ansi, Plain, Serializer as _};
use crate::styled_line::StyledLine;
use crate::test_support::screen::{history, wrapped_row_list};
use crate::test_support::script;
use crate::test_support::solo::Solo;
use crate::test_support::tty_frame::{started_tty, stdout};
use crate::test_support::tty_terminal::terminal_in;
use std::time::Duration;

fn frame_list(record_list: &[Record]) -> Vec<Frame> {
	solo_frame_list(
		Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true)),
		record_list,
	)
}

fn solo_frame_list(mut tty: Solo<Tty>, record_list: &[Record]) -> Vec<Frame> {
	record_list.iter().map(|record| tty.apply(record)).collect()
}

fn ascii(line: &StyledLine) -> String {
	Ansi::new(&THEME, GlyphMode::Ascii, true).line(line)
}

#[test]
fn byte_stream_of_a_passing_task() {
	let record_list = [
		script::run_started(Some((4, 40))),
		script::started(1, "build"),
		script::output(1, "held"),
		script::finished(1, TaskOutcome::Passed, 5),
		script::summary(TaskOutcome::Passed, 1, 1, 7),
	];
	let start = ascii(&layout::task_running(
		&label!("build"),
		None,
		Duration::ZERO,
	));
	let done = ascii(&layout::task_finished(
		TaskOutcome::Passed,
		&label!("build"),
		None,
		5,
		LineShape::Terminal,
	));
	let count = RunCount {
		passed: 1,
		failed: 0,
		total: 1,
	};
	let summary = ascii(&layout::summary(
		TaskOutcome::Passed,
		count,
		7,
		LineShape::Terminal,
	));
	assert_eq!(
		frame_list(&record_list),
		[
			Frame::default(),
			stdout(format!("\x1b[?7l{start}\x1b[?7h")),
			Frame::default(),
			stdout(format!("\r\x1b[J{done}\r\n")),
			stdout(format!("{summary}\r\n")),
		]
	);
}

#[test]
fn frame_without_live_region_leaves_autowrap_alone() {
	let frame = frame_list(&[script::summary(TaskOutcome::Passed, 0, 0, 1)]);
	let count = RunCount {
		passed: 0,
		failed: 0,
		total: 0,
	};
	let summary = ascii(&layout::summary(
		TaskOutcome::Passed,
		count,
		1,
		LineShape::Terminal,
	));
	assert_eq!(frame, [stdout(format!("{summary}\r\n"))]);
}

#[test]
fn message_line_goes_to_stdout_above_live_region() {
	let record_list = [
		script::started(1, "build"),
		script::warn("careful"),
		script::error("broken"),
	];
	let start = ascii(&layout::task_running(
		&label!("build"),
		None,
		Duration::ZERO,
	));
	let frame = frame_list(&record_list);
	assert_eq!(
		frame[1],
		stdout(format!(
			"\r\x1b[J\x1b[33m\x1b[1mwarning\x1b[0m: careful\r\n\x1b[?7l{start}\x1b[?7h"
		))
	);
	assert!(frame[2].0.iter().all(|pair| pair.0 == Sink::Stdout));
}

#[test]
fn output_of_unknown_task_draws_nothing() {
	let frame = frame_list(&[script::output(9, "stray")]);
	assert_eq!(frame, [Frame::default()]);
}

#[test]
fn every_live_draw_restores_autowrap() {
	let mut record_list = vec![
		script::run_started(Some((6, 30))),
		script::started(1, "build"),
		script::started(2, "test"),
	];
	record_list.extend(script::output_list(0, 60, 1, 8));
	record_list.extend(script::output_list(30, 60, 2, 8));
	record_list.push(script::warn("careful"));
	record_list.push(script::resized(3, 20));
	record_list.push(script::finished(1, TaskOutcome::Failed, 9));
	record_list.push(script::finished(2, TaskOutcome::Passed, 9));
	record_list.push(script::summary(TaskOutcome::Failed, 1, 2, 9));
	let text_list: Vec<String> = frame_list(&record_list)
		.into_iter()
		.flat_map(|frame| frame.0)
		.map(|(_, text)| text)
		.collect();
	let live_draw_list: Vec<&String> = text_list
		.iter()
		.filter(|text| text.contains("\x1b[?7l"))
		.collect();
	assert!(live_draw_list.len() > 10);
	assert!(
		live_draw_list
			.iter()
			.all(|text| { text.matches("\x1b[?7l").count() == 1 && text.ends_with("\x1b[?7h") })
	);
}

#[test]
fn diagnostic_line_and_child_line_wrap() {
	let warning = format!("{}last", "word ".repeat(40));
	let long_output = "x".repeat(200);
	let record_list = [
		script::run_started(Some((6, 80))),
		script::started(1, "build"),
		script::warn(&warning),
		script::output(1, &long_output),
		script::finished(1, TaskOutcome::Failed, 9),
	];
	let tmp = tempfile::tempdir().unwrap();
	let mut parser = terminal_in(tmp.path(), GlyphMode::Ascii, (6, 80), &record_list);
	let pointer = tmp.path().join("build.log").display().to_string();
	let mut expected = row_wrapped(&format!("warning: {warning}"), 80);
	expected.push("RUN  build".to_owned());
	expected.extend(row_wrapped(&long_output, 80));
	expected.extend(row_wrapped(&pointer, 80));
	expected.push("KO   build      9ms".to_owned());
	assert_eq!(history(&mut parser), expected);
	assert!(expected[2].ends_with("word last"), "{expected:?}");
}

fn row_wrapped(text: &str, col_count: usize) -> Vec<String> {
	let char_list: Vec<char> = text.chars().collect();
	char_list
		.chunks(col_count)
		.map(|chunk| chunk.iter().collect())
		.collect()
}

#[test]
fn tty_failure_block_matches_append() {
	let tmp = tempfile::tempdir().unwrap();
	let mut record_list = vec![
		script::run_started(Some((4, 80))),
		script::started(1, "build"),
	];
	record_list.extend(script::output_list(10, 100, 1, 6));
	record_list.push(script::timed(
		1000,
		script::finished(1, TaskOutcome::Failed, 1250),
	));
	let mut append = Solo::in_dir(
		Append::new(
			Box::new(Plain::new(&THEME)),
			false,
			Sink::RunLog,
			LineShape::Terminal,
		),
		tmp.path(),
	);
	let append_text: String = record_list
		.iter()
		.flat_map(|record| append.apply(record).0)
		.map(|(_, text)| text)
		.collect();
	let expected: Vec<String> = append_text
		.lines()
		.flat_map(|line| wrapped_row_list(line, 80))
		.collect();
	let mut parser = terminal_in(tmp.path(), GlyphMode::Ascii, (4, 80), &record_list);
	assert_eq!(history(&mut parser), expected);
	assert_eq!(append_text.lines().count(), 9);
}

#[test]
fn same_record_list_gives_same_byte_stream() {
	let mut record_list = vec![
		script::run_started(Some((5, 30))),
		script::started(1, "build"),
	];
	record_list.extend((0_u32..20).map(|index| script::output(1, &format!("l{index}"))));
	record_list.push(script::finished(1, TaskOutcome::Failed, 9));
	let tmp = tempfile::tempdir().unwrap();
	let replay = || {
		solo_frame_list(
			Solo::in_dir(Tty::new(&THEME, GlyphMode::Ascii, true), tmp.path()),
			&record_list,
		)
	};
	assert_eq!(replay(), replay());
}

#[test]
fn abandon_ends_the_live_region_with_a_line_end() {
	let mut tty = started_tty();
	assert_eq!(tty.abandon(), stdout("\r\n".to_owned()));
	assert_eq!(tty.abandon(), Frame::default());
}
