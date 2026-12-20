use crate::core_theme::THEME;
use crate::event::{Event, Record, TaskOutcome};
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::projection::{Append, Sink};
use crate::resource::path;
use crate::serializer::Plain;
use crate::test_support::screen::{history, visible, wrapped_row_list};
use crate::test_support::script::{
	self, finished, output, output_list, run_started, run_tick, started, started_with, summary,
	timed,
};
use crate::test_support::solo::Solo;
use crate::test_support::tty_terminal::{
	ascii_terminal, frame_text_list, live_frame_count, terminal_in,
};
use crate::{label, prose, resource};
use std::path::Path;

const COMPILER_ERROR: &str = "src/main.rs:12:5: error[E0308]: mismatched types, expected `u16`, found `usize` in this long compiler message";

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
