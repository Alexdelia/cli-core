use std::time::Duration;

use super::Tty;
use crate::core_theme::THEME;
use crate::event::{Record, TaskOutcome};
use crate::glyph::GlyphMode;
use crate::label;
use crate::layout::{self, LineShape, RunCount};
use crate::projection::{Append, Frame, Sink};
use crate::serializer::{Ansi, Plain, Serializer as _};
use crate::styled_line::StyledLine;
use crate::test_support::screen::{history, visible, wrapped_row_list};
use crate::test_support::script;
use crate::test_support::solo::Solo;
use crate::test_support::tty_terminal::{ascii_terminal, terminal, terminal_in};

fn frame_list(record_list: &[Record]) -> Vec<Frame> {
	solo_frame_list(
		Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true)),
		record_list,
	)
}

fn solo_frame_list(mut tty: Solo<Tty>, record_list: &[Record]) -> Vec<Frame> {
	record_list.iter().map(|record| tty.apply(record)).collect()
}

fn stdout(text: String) -> Frame {
	Frame(vec![(Sink::Stdout, text)])
}

fn ascii(line: &StyledLine) -> String {
	Ansi::new(&THEME, GlyphMode::Ascii, true).line(line)
}

#[test]
fn uncolored_view_has_no_sgr() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, false));
	tty.feed(&[script::timed(-100, script::run_started(Some((4, 40))))]);
	tty.feed(&[script::timed(-100, script::started(1, "build"))]);
	let frame = timed_output(&mut tty, 0, "hello\n");
	let text: String = frame.0.into_iter().map(|(_, text)| text).collect();
	assert!(text.contains("hello"), "{text:?}");
	assert!(
		!text.contains("\x1b[0m") && !text.contains("\x1b[1;"),
		"{text:?}"
	);
}

fn started_tty() -> Solo<Tty> {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true));
	tty.feed(&[script::timed(-100, script::run_started(Some((4, 40))))]);
	tty.feed(&[script::timed(-100, script::started(1, "build"))]);
	tty
}

#[test]
fn debug_is_drawn_above_the_live_region_only_when_asked() {
	let mut hidden = started_tty();
	assert_eq!(hidden.apply(&script::debug()), Frame::default());
	let mut shown = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, false).showing_debug(true));
	shown.feed(&[script::timed(-100, script::run_started(Some((4, 40))))]);
	shown.feed(&[script::timed(-100, script::started(1, "build"))]);
	let text: String = shown
		.apply(&script::debug())
		.0
		.into_iter()
		.map(|(_, text)| text)
		.collect();
	assert!(text.contains("debug: proc: spawned"), "{text:?}");
}

fn timed_output(tty: &mut Solo<Tty>, millisecond: i64, text: &str) -> Frame {
	tty.apply(&script::timed(millisecond, script::output(1, text)))
}

fn timed_tick(tty: &mut Solo<Tty>, millisecond: i64) -> Frame {
	tty.apply(&script::timed(millisecond, script::tick(1)))
}

fn frame_text(frame: Frame) -> String {
	frame.0.into_iter().map(|(_, text)| text).collect()
}

#[test]
fn debug_leaves_the_live_region_alone() {
	let mut tty = started_tty();
	assert_eq!(tty.apply(&script::debug()), Frame::default());
}

#[test]
fn erase_live_clears_the_region_once() {
	let mut tty = started_tty();
	assert_eq!(tty.erase_live(), stdout("\r\x1b[J".to_owned()));
	assert_eq!(tty.erase_live(), Frame::default());
}

#[test]
fn held_live_region_stays_erased_until_released() {
	let mut tty = started_tty();
	assert_eq!(tty.hold_live(), stdout("\r\x1b[J".to_owned()));
	assert_eq!(tty.hold_live(), Frame::default());
	assert_eq!(timed_output(&mut tty, 0, "first"), Frame::default());
	assert_eq!(timed_tick(&mut tty, 1000), Frame::default());
	assert_eq!(tty.release_live(), Frame::default());
	let text = frame_text(tty.release_live());
	assert!(text.starts_with("\x1b[?7l"), "{text:?}");
	assert!(text.ends_with("first\x1b[?7h"), "{text:?}");
}

#[test]
fn held_live_region_keeps_permanent_line() {
	let mut tty = started_tty();
	let _frame = tty.hold_live();
	let text = frame_text(tty.apply(&script::finished(1, TaskOutcome::Passed, 1)));
	assert!(text.contains("build"), "{text:?}");
	assert!(!text.contains("RUN"), "{text:?}");
}

#[test]
fn redraw_live_draws_the_region_again() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	let text = frame_text(tty.redraw_live());
	assert!(text.starts_with("\x1b[1F\x1b[J\x1b[?7l"), "{text:?}");
	assert!(text.ends_with("first\x1b[?7h"), "{text:?}");
}

#[test]
fn redraw_frame() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true));
	let long_command = "x".repeat(94);
	let wide = "\u{4e2d}".repeat(30);
	let overlong = "y".repeat(60);
	let record_list = [
		script::timed(0, script::run_started(Some((14, 40)))),
		script::timed(
			0,
			script::started_with(1, "build", &["cargo", &long_command]),
		),
		script::timed(0, script::started(2, "test")),
		script::timed(10, script::output(1, "plain line")),
		script::timed(20, script::output(1, "tab\tseparated")),
		script::timed(30, script::output(1, &wide)),
		script::timed(
			40,
			script::output_byte_record(1, b"\x1b[31mred\x1b[0m text"),
		),
		script::timed(50, script::output(1, &overlong)),
		script::timed(60, script::output(2, "running 3 tests")),
		script::timed(70, script::partial(2, "Building 3/8")),
	];
	for record in &record_list {
		let _frame = tty.apply(record);
	}
	let frame = frame_text(tty.redraw_live());
	let row_list: Vec<String> = frame
		.split("\r\n")
		.map(|row| row.escape_default().to_string())
		.collect();
	insta::with_settings!({ prepend_module_to_snapshot => false }, {
		insta::assert_snapshot!("tty_redraw_frame", row_list.join("\n"));
	});
}

#[test]
fn redraw_live_without_live_region_draws_nothing() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true));
	assert_eq!(tty.redraw_live(), Frame::default());
}

#[test]
fn redraw_after_erase_live_erases_nothing_above() {
	let mut tty = started_tty();
	let _frame = tty.erase_live();
	let text = frame_text(tty.apply(&script::info()));
	assert!(text.starts_with("\x1b[34m\x1b[1mINFO"), "{text:?}");
}

#[test]
fn tick_draws_held_output() {
	let mut tty = started_tty();
	assert_ne!(timed_output(&mut tty, 0, "first"), Frame::default());
	assert_eq!(timed_output(&mut tty, 20, "second"), Frame::default());
	let text = frame_text(timed_tick(&mut tty, 70));
	assert!(text.contains("second"));
}

#[test]
fn tick_redraws_the_elapsed_of_a_silent_task() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, false));
	tty.feed(&[script::timed(-100, script::run_started(Some((4, 40))))]);
	tty.feed(&[script::timed(-100, script::started(1, "build"))]);
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	let one_second = frame_text(timed_tick(&mut tty, 1150));
	assert!(one_second.contains("build\t1s\r\nfirst"), "{one_second:?}");
	let three_second = frame_text(tty.apply(&script::timed(3100, script::run_tick())));
	assert!(
		three_second.contains("build\t3s\r\nfirst"),
		"{three_second:?}"
	);
}

#[test]
fn tick_without_a_running_task_draws_nothing() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(
		0,
		script::finished(1, TaskOutcome::Passed, 1),
	)]);
	assert_eq!(timed_tick(&mut tty, 1000), Frame::default());
}

#[test]
fn tick_before_throttle_due_draws_nothing() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	tty.feed(&[script::timed(20, script::output(1, "second"))]);
	assert_eq!(timed_tick(&mut tty, 40), Frame::default());
}

#[test]
fn partial_held_by_throttle_then_drawn_by_tick() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	let held = tty.apply(&script::timed(20, script::partial(1, "Building 3/8")));
	assert_eq!(held, Frame::default());
	let text = frame_text(timed_tick(&mut tty, 70));
	assert!(text.ends_with("first\r\nBuilding 3/8\x1b[?7h"), "{text:?}");
}

#[test]
fn partial_of_a_task_not_running_draws_nothing() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(
		0,
		script::finished(1, TaskOutcome::Passed, 1),
	)]);
	let late = script::timed(100, script::partial(1, "late 1/8"));
	assert_eq!(tty.apply(&late), Frame::default());
	let stray = script::timed(200, script::partial(9, "stray 1/8"));
	assert_eq!(tty.apply(&stray), Frame::default());
	assert_eq!(timed_tick(&mut tty, 300), Frame::default());
	assert_eq!(tty.redraw_live(), Frame::default());
}

#[test]
fn partial_of_an_unknown_task_leaves_the_throttle_alone() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	tty.feed(&[script::timed(60, script::partial(9, "stray 1/8"))]);
	let text = frame_text(timed_output(&mut tty, 70, "second"));
	assert!(text.ends_with("second\x1b[?7h"), "{text:?}");
}

#[test]
fn partial_without_size_draws_nothing() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true));
	tty.feed(&[script::started(1, "build")]);
	let partial = script::timed(100, script::partial(1, "Building 3/8"));
	assert_eq!(tty.apply(&partial), Frame::default());
	let text = frame_text(timed_tick(&mut tty, 200));
	assert!(!text.contains("Building"), "{text:?}");
}

#[test]
fn structural_redraw_restarts_the_throttle() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	tty.feed(&[script::timed(20, script::output(1, "second"))]);
	tty.feed(&[script::timed(30, script::warn("careful"))]);
	assert_eq!(timed_tick(&mut tty, 60), Frame::default());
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

fn long_argument() -> String {
	"x".repeat(94)
}

#[test]
fn long_command_is_cut_before_the_duration() {
	let argument = long_argument();
	let record_list = [
		script::run_started(Some((6, 40))),
		script::started_with(1, "build", &["cargo", &argument]),
		script::finished(1, TaskOutcome::Failed, 1250),
	];
	let mut parser = ascii_terminal(6, 40, &record_list);
	assert_eq!(
		history(&mut parser),
		[format!("KO   build cargo {}... 1s 250ms", "x".repeat(11))]
	);
}

#[test]
fn running_long_command_is_cut_with_an_ellipsis() {
	let argument = long_argument();
	let record_list = [
		script::run_started(Some((6, 40))),
		script::started_with(1, "build", &["cargo", &argument]),
	];
	let parser = ascii_terminal(6, 40, &record_list);
	assert_eq!(
		visible(&parser),
		[format!("RUN  build cargo {}... 0s", "x".repeat(11))]
	);
}

#[test]
fn nerd_ellipsis_is_one_cell() {
	let argument = long_argument();
	let record_list = [
		script::run_started(Some((6, 40))),
		script::started_with(1, "build", &["cargo", &argument]),
	];
	let parser = terminal(GlyphMode::Nerd, 6, 40, &record_list);
	assert_eq!(
		visible(&parser),
		[format!(
			"\u{f144} build cargo {}\u{2026} 0s",
			"x".repeat(16)
		)]
	);
}

#[test]
fn fitting_task_line_is_unchanged() {
	let record_list = [
		script::run_started(Some((6, 40))),
		script::started_with(1, "build", &["cargo", "build"]),
		script::finished(1, TaskOutcome::Passed, 340),
	];
	let mut parser = ascii_terminal(6, 40, &record_list);
	assert_eq!(history(&mut parser), ["OK   build cargo build  340ms"]);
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
