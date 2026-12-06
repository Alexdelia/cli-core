use std::path::Path;

use crate::core_theme::THEME;
use crate::event::{Event, Record, Stream, TaskOutcome};
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::projection::{Append, Sink};
use crate::resource::path;
use crate::serializer::Plain;
use crate::test_support::screen::{history, history_cell_fgcolor, visible, wrapped_row_list};
use crate::test_support::script::{
	self, finished, output, output_list, partial, partial_on, resized, run_started, run_tick,
	started, started_with, summary, timed,
};
use crate::test_support::solo::Solo;
use crate::test_support::tty_terminal::{
	ascii_terminal, frame_text_list, live_frame_count, terminal, terminal_in,
};
use crate::{label, prose, resource};

const COMPILER_ERROR: &str = "src/main.rs:12:5: error[E0308]: mismatched types, expected `u16`, found `usize` in this long compiler message";

#[test]
fn tty_success_collapses() {
	let mut record_list = vec![run_started(Some((24, 80))), started(1, "build")];
	record_list.extend(output_list(10, 100, 1, 3));
	record_list.push(timed(400, finished(1, TaskOutcome::Passed, 340)));
	let mut parser = ascii_terminal(24, 80, &record_list);
	assert_eq!(parser.screen().contents(), "OK   build      340ms");
	assert_eq!(history(&mut parser), ["OK   build      340ms"]);
	let cell = parser.screen().cell(0, 0).unwrap();
	assert_eq!(cell.fgcolor(), vt100::Color::Idx(2));
	assert!(cell.bold());
	let label_cell = parser.screen().cell(0, 5).unwrap();
	assert_eq!(label_cell.fgcolor(), vt100::Color::Idx(5));
}

#[test]
fn tty_nerd_glyph_on_finished_line() {
	let record_list = [
		run_started(Some((24, 80))),
		started(1, "build"),
		timed(400, finished(1, TaskOutcome::Passed, 340)),
	];
	let parser = terminal(GlyphMode::Nerd, 24, 80, &record_list);
	assert_eq!(parser.screen().contents(), "\u{f058} build 340ms");
}

#[test]
fn tty_failure_block_replaces_the_window() {
	let tmp = tempfile::tempdir().unwrap();
	let mut record_list = vec![run_started(Some((6, 80))), started(1, "build")];
	record_list.extend(output_list(10, 100, 1, 10));
	record_list.push(timed(2000, finished(1, TaskOutcome::Failed, 1250)));
	let mut parser = terminal_in(tmp.path(), GlyphMode::Ascii, (6, 80), &record_list);
	let mut expected = vec!["RUN  build".to_owned()];
	expected.extend((1_u32..=10).map(|index| format!("line {index}")));
	let pointer = format!("{}/build.log", tmp.path().display());
	expected.extend(wrapped_row_list(&pointer, 80));
	expected.push("KO   build      1s 250ms".to_owned());
	assert_eq!(history(&mut parser), expected);
}

#[test]
fn failure_block_keeps_child_color() {
	let record_list = [
		run_started(Some((10, 40))),
		started(1, "build"),
		timed(100, output(1, "\x1b[31mboom")),
		timed(2000, finished(1, TaskOutcome::Failed, 1250)),
	];
	let mut parser = ascii_terminal(10, 40, &record_list);
	let row_list = history(&mut parser);
	assert_eq!(row_list[..2], ["RUN  build", "boom"]);
	assert_eq!(
		history_cell_fgcolor(&mut parser, 1, 0),
		Some(vt100::Color::Idx(1))
	);
}

#[test]
fn tty_window_rolls() {
	let mut record_list = vec![run_started(Some((4, 80))), started(1, "build")];
	record_list.extend(output_list(100, 100, 1, 10));
	let mut parser = ascii_terminal(4, 80, &record_list);
	let live = ["RUN  build      1s", "line 8", "line 9", "line 10"];
	assert_eq!(visible(&parser), live);
	assert_eq!(history(&mut parser), live);
	assert!(parser.screen().cell(0, 0).unwrap().dim());
}

#[test]
fn tty_running_task_pair_shares_row_set() {
	let mut record_list = vec![
		run_started(Some((7, 80))),
		started(1, "alpha"),
		started(2, "beta"),
	];
	for index in 1..=5 {
		record_list.push(timed(index * 100, output(1, &format!("a{index}"))));
		record_list.push(timed(index * 100 + 50, output(2, &format!("b{index}"))));
	}
	let mut parser = ascii_terminal(7, 80, &record_list);
	let live = [
		"RUN  alpha      0s",
		"a4",
		"a5",
		"RUN  beta       0s",
		"b4",
		"b5",
	];
	assert_eq!(visible(&parser), live);
	assert_eq!(history(&mut parser), live);
}

#[test]
fn tty_resize_shrinks_window() {
	let mut record_list = vec![run_started(Some((10, 80))), started(1, "build")];
	record_list.extend(output_list(100, 100, 1, 5));
	record_list.push(timed(700, resized(3, 80)));
	let parser = ascii_terminal(10, 80, &record_list);
	assert_eq!(visible(&parser), ["RUN  build      0s", "line 4", "line 5"]);
}

#[test]
fn tty_resize_grows_window_with_history() {
	let mut record_list = vec![run_started(Some((3, 80))), started(1, "build")];
	record_list.extend(output_list(100, 100, 1, 5));
	record_list.push(timed(700, resized(10, 80)));
	let parser = ascii_terminal(3, 80, &record_list);
	assert_eq!(
		visible(&parser),
		[
			"RUN  build      0s",
			"line 1",
			"line 2",
			"line 3",
			"line 4",
			"line 5"
		]
	);
}

#[test]
fn tty_tiny_terminal() {
	let mut record_list = vec![run_started(Some((1, 4))), started(1, "build")];
	record_list.extend(output_list(100, 100, 1, 3));
	let running = ascii_terminal(1, 4, &record_list);
	assert_eq!(visible(&running), ["RUN "]);
	record_list.push(timed(500, finished(1, TaskOutcome::Passed, 340)));
	record_list.push(timed(600, started(2, "test")));
	record_list.extend(output_list(700, 100, 2, 3));
	record_list.push(timed(1100, finished(2, TaskOutcome::Failed, 5)));
	let tmp = tempfile::tempdir().unwrap();
	let mut parser = terminal_in(tmp.path(), GlyphMode::Ascii, (1, 4), &record_list);
	let pointer: Vec<char> = tmp
		.path()
		.join("test.log")
		.display()
		.to_string()
		.chars()
		.collect();
	let mut expected: Vec<String> = ["OK  ", "RUN ", "line", " 1", "line", " 2", "line", " 3"]
		.map(str::to_owned)
		.to_vec();
	expected.extend(pointer.chunks(4).map(|chunk| chunk.iter().collect()));
	expected.push("KO  ".to_owned());
	assert_eq!(history(&mut parser), expected);
}

#[test]
fn tty_truncates_long_line() {
	let long_output = format!("\x1b[31m{}\x1b[0m", "x".repeat(50));
	let record_list = [
		run_started(Some((5, 20))),
		started(1, "a-very-long-task-label"),
		timed(100, output(1, &long_output)),
	];
	let parser = ascii_terminal(5, 20, &record_list);
	assert_eq!(
		visible(&parser),
		["RUN  a-very-long-tas", "xxxxxxxxxxxxxxxxxxxx"]
	);
	assert_eq!(
		parser.screen().cell(0, 19).unwrap().fgcolor(),
		vt100::Color::Idx(5)
	);
	assert_eq!(
		parser.screen().cell(1, 19).unwrap().fgcolor(),
		vt100::Color::Idx(1)
	);
}

#[test]
fn tty_window_shows_child_color() {
	let record_list = [
		run_started(Some((5, 40))),
		started(1, "build"),
		timed(100, output(1, "\x1b[31mred\x1b[0m done")),
	];
	let parser = ascii_terminal(5, 40, &record_list);
	assert_eq!(visible(&parser), ["RUN  build      0s", "red done"]);
	assert_eq!(
		parser.screen().cell(1, 0).unwrap().fgcolor(),
		vt100::Color::Idx(1)
	);
	assert_eq!(
		parser.screen().cell(1, 4).unwrap().fgcolor(),
		vt100::Color::Default
	);
}

fn throttle_record_list(start_ms: i64, step_ms: i64) -> Vec<Record> {
	let mut record_list = vec![run_started(Some((10, 80))), started(1, "build")];
	record_list.extend(output_list(start_ms, step_ms, 1, 100));
	record_list
}

#[test]
fn tty_redraw_throttled() {
	let fast = throttle_record_list(0, 1);
	let fast_text_list = frame_text_list(GlyphMode::Ascii, &fast);
	assert_eq!(live_frame_count(&fast_text_list, "RUN  build"), 2);
	let held = ascii_terminal(10, 80, &fast);
	assert_eq!(visible(&held).last().map(String::as_str), Some("line 51"));

	let slow = throttle_record_list(50, 50);
	let slow_text_list = frame_text_list(GlyphMode::Ascii, &slow);
	assert_eq!(live_frame_count(&slow_text_list, "RUN  build"), 101);
	let unthrottled = ascii_terminal(10, 80, &slow);
	assert_eq!(
		visible(&unthrottled).last().map(String::as_str),
		Some("line 100")
	);

	let mut fast_finished = fast;
	fast_finished.push(timed(100, finished(1, TaskOutcome::Failed, 100)));
	let mut slow_finished = slow;
	slow_finished.push(timed(6000, finished(1, TaskOutcome::Failed, 100)));
	let tmp = tempfile::tempdir().unwrap();
	let mut fast_parser = terminal_in(tmp.path(), GlyphMode::Ascii, (10, 80), &fast_finished);
	let mut slow_parser = terminal_in(tmp.path(), GlyphMode::Ascii, (10, 80), &slow_finished);
	let fast_history = history(&mut fast_parser);
	assert_eq!(fast_history, history(&mut slow_parser));
	assert_eq!(fast_history[..2], ["RUN  build", "line 1"]);
	let pointer = format!("{}/build.log", tmp.path().display());
	assert_eq!(
		fast_history.len(),
		102 + wrapped_row_list(&pointer, 80).len()
	);
}

#[test]
fn tty_final_screen_equals_terminal_append() {
	let mut record_list = vec![
		run_started(Some((8, 80))),
		script::info(),
		started(1, "build"),
	];
	record_list.extend(output_list(10, 30, 1, 4));
	record_list.push(timed(200, finished(1, TaskOutcome::Passed, 190)));
	record_list.push(timed(200, started(2, "test")));
	record_list.extend(output_list(210, 20, 2, 12));
	record_list.push(timed(
		400,
		script::at(
			Some(2),
			Event::Warn(prose!("slow {}", resource::label(label!("test"))).into()),
		),
	));
	record_list.push(timed(500, finished(2, TaskOutcome::Failed, 300)));
	record_list.push(timed(
		510,
		script::at(
			None,
			Event::Error(prose!("{} failed", resource::label(label!("test"))).into()),
		),
	));
	record_list.push(timed(520, summary(TaskOutcome::Failed, 1, 2, 90)));

	let tmp = tempfile::tempdir().unwrap();
	let mut run_log = Solo::in_dir(
		Append::new(
			Box::new(Plain::new(&THEME)),
			false,
			Sink::RunLog,
			LineShape::Terminal,
		),
		tmp.path(),
	);
	let run_log_text: String = record_list
		.iter()
		.flat_map(|record| run_log.apply(record).0)
		.map(|(_, text)| text)
		.collect();
	let expected: Vec<String> = run_log_text
		.lines()
		.flat_map(|line| wrapped_row_list(line, 80))
		.collect();

	let mut parser = terminal_in(tmp.path(), GlyphMode::Ascii, (8, 80), &record_list);
	assert_eq!(history(&mut parser), expected);
	assert_eq!(run_log_text.lines().count(), 20);
}

#[test]
fn partial_shows_as_last_window_line() {
	let record_list = [
		run_started(Some((4, 80))),
		started(1, "build"),
		timed(100, output(1, "a")),
		timed(200, output(1, "b")),
		timed(300, partial(1, "Building 3/8")),
	];
	let parser = ascii_terminal(4, 80, &record_list);
	assert_eq!(
		visible(&parser),
		["RUN  build      0s", "a", "b", "Building 3/8"]
	);
}

#[test]
fn partial_redrawn_in_place() {
	let record_list = [
		run_started(Some((4, 80))),
		started(1, "build"),
		timed(100, output(1, "a")),
		timed(200, partial(1, "1/8")),
		timed(260, partial(1, "2/8")),
	];
	let mut parser = ascii_terminal(4, 80, &record_list);
	assert_eq!(visible(&parser).last().map(String::as_str), Some("2/8"));
	assert!(!history(&mut parser).contains(&"1/8".to_owned()));
}

#[test]
fn partial_goes_with_its_line_end() {
	let record_list = [
		run_started(Some((4, 80))),
		started(1, "build"),
		timed(100, partial(1, "1/8")),
		timed(200, output(1, "done")),
	];
	let mut parser = ascii_terminal(4, 80, &record_list);
	assert_eq!(visible(&parser), ["RUN  build      0s", "done"]);
	assert!(!history(&mut parser).contains(&"1/8".to_owned()));
}

#[test]
fn partial_gone_when_task_finishes() {
	let record_list = [
		run_started(Some((6, 80))),
		started(1, "build"),
		timed(100, output(1, "a")),
		timed(200, partial(1, "Building 3/8")),
		timed(300, finished(1, TaskOutcome::Failed, 300)),
		timed(310, summary(TaskOutcome::Failed, 0, 1, 310)),
	];
	let tmp = tempfile::tempdir().unwrap();
	let mut run_log = Solo::in_dir(
		Append::new(
			Box::new(Plain::new(&THEME)),
			false,
			Sink::RunLog,
			LineShape::Terminal,
		),
		tmp.path(),
	);
	let run_log_text: String = record_list
		.iter()
		.flat_map(|record| run_log.apply(record).0)
		.map(|(_, text)| text)
		.collect();
	let expected: Vec<String> = run_log_text
		.lines()
		.flat_map(|line| wrapped_row_list(line, 80))
		.collect();
	let mut parser = terminal_in(tmp.path(), GlyphMode::Ascii, (6, 80), &record_list);
	let row_list = history(&mut parser);
	assert_eq!(row_list, expected);
	assert!(row_list.iter().all(|row| !row.contains("3/8")));
}

#[test]
fn partial_shares_window_row() {
	let record_list = [
		run_started(Some((3, 80))),
		started(1, "build"),
		timed(100, output(1, "early")),
		timed(200, output(1, "late")),
		timed(300, partial(1, "2/8")),
	];
	let parser = ascii_terminal(3, 80, &record_list);
	assert_eq!(visible(&parser), ["RUN  build      0s", "late", "2/8"]);
}

#[test]
fn partial_per_stream() {
	let record_list = [
		run_started(Some((5, 80))),
		started(1, "build"),
		timed(100, partial_on(1, Stream::Stderr, b"err 1/8")),
		timed(200, partial_on(1, Stream::Stdout, b"out 2/8")),
	];
	let parser = ascii_terminal(5, 80, &record_list);
	assert_eq!(
		visible(&parser),
		["RUN  build      0s", "out 2/8", "err 1/8"]
	);
}

#[test]
fn partial_keeps_child_color() {
	let record_list = [
		run_started(Some((4, 40))),
		started(1, "build"),
		timed(100, partial(1, "\x1b[32m2/8")),
	];
	let parser = ascii_terminal(4, 40, &record_list);
	assert_eq!(visible(&parser), ["RUN  build      0s", "2/8"]);
	assert_eq!(
		parser.screen().cell(1, 0).unwrap().fgcolor(),
		vt100::Color::Idx(2)
	);
}

#[test]
fn long_compiler_error_in_a_failure_block_wraps_and_keeps_every_char() {
	let record_list = [
		run_started(Some((24, 80))),
		started(1, "build"),
		timed(100, output(1, COMPILER_ERROR)),
		timed(200, finished(1, TaskOutcome::Failed, 200)),
	];
	let mut parser = ascii_terminal(24, 80, &record_list);
	let row_list = history(&mut parser);
	let wrapped = wrapped_row_list(COMPILER_ERROR, 80);
	assert_eq!(wrapped.len(), 2);
	assert_eq!(row_list[1..3], wrapped);
	assert_eq!(row_list[1..3].concat(), COMPILER_ERROR);
}

#[test]
fn long_info_line_wraps() {
	let long_path = format!("/{}", "segment/".repeat(15));
	let info = script::at(None, Event::Info(vec![path::file(Path::new(&long_path))]));
	let parser = ascii_terminal(6, 40, &[run_started(Some((6, 40))), info]);
	let shown = visible(&parser).concat();
	assert!(shown.ends_with(&long_path), "{shown:?}");
}

#[test]
fn silent_task_elapsed_advances_with_a_tick() {
	let mut record_list = vec![run_started(Some((6, 40))), started(1, "build")];
	let mut shown_list = Vec::new();
	for second in 1..=4 {
		record_list.push(timed(second * 1000, run_tick()));
		shown_list.push(visible(&ascii_terminal(6, 40, &record_list)));
	}
	assert_eq!(
		shown_list,
		[
			["RUN  build      1s"],
			["RUN  build      2s"],
			["RUN  build      3s"],
			["RUN  build      4s"],
		]
	);
}

#[test]
fn long_task_line_is_cut_and_keeps_the_elapsed_then_the_duration() {
	let argument = "x".repeat(94);
	let mut record_list = vec![
		run_started(Some((6, 40))),
		started_with(1, "build", &["cargo", &argument]),
		timed(1250, run_tick()),
	];
	let running = ascii_terminal(6, 40, &record_list);
	assert_eq!(
		visible(&running),
		[format!("RUN  build cargo {}... 1s", "x".repeat(11))]
	);
	record_list.push(timed(1300, finished(1, TaskOutcome::Passed, 1300)));
	let mut done = ascii_terminal(6, 40, &record_list);
	assert_eq!(
		history(&mut done),
		[format!("OK   build cargo {}... 1s 300ms", "x".repeat(11))]
	);
}

#[test]
fn elapsed_after_a_held_phase_counts_the_whole_wait() {
	let record_list = [
		run_started(Some((6, 40))),
		started(1, "build"),
		timed(100, output(1, "ready")),
		timed(4000, run_tick()),
	];
	let parser = ascii_terminal(6, 40, &record_list);
	assert_eq!(visible(&parser), ["RUN  build      4s", "ready"]);
}
