use crate::core_theme::THEME;
use crate::event::{Stream, TaskOutcome};
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::projection::{Append, Sink};
use crate::serializer::Plain;
use crate::test_support::screen::{history, visible, wrapped_row_list};
use crate::test_support::script::{
	finished, output, partial, partial_on, run_started, started, summary, timed,
};
use crate::test_support::solo::Solo;
use crate::test_support::tty_terminal::{ascii_terminal, terminal_in};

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
