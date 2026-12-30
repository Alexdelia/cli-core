use std::iter;
use std::num::NonZeroU16;
use std::path::Path;

use clock::Clock as _;

use super::screen_run::{colored_partial_run, resized_build};
use crate::THEME;
use crate::console::Mode;
use crate::event::{Event, Stream, TaskId, TerminalSize};
use crate::event_log::{EventLog, render_run};
use crate::label;
use crate::layout::LineShape;
use crate::projection::{Append, Sink};
use crate::run_dir::DEFAULT_RETENTION;
use crate::serializer::Plain;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{SIZE_POLL_INTERVAL, clock, header, line};
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::{event_list, recorded};
use crate::test_support::run_input::task_start;
use crate::test_support::screen::{history, visible, wrapped_row_list};
use crate::test_support::shared_buffer::SharedBuffer;
use crate::test_support::solo::Solo;

const CHECKED: TerminalSize = TerminalSize { cols: 40, rows: 10 };
const CHECK_LINE_COUNT: usize = 12;
const CHECK_START: TerminalSize = TerminalSize {
	cols: 200,
	rows: 24,
};
pub(super) const PARTIAL_RUN: TerminalSize = TerminalSize { cols: 200, rows: 6 };
pub(super) const RESIZED: TerminalSize = TerminalSize { cols: 160, rows: 6 };
const SCROLLBACK_ROW_COUNT: usize = 1000;
const START: TerminalSize = TerminalSize {
	cols: 200,
	rows: 10,
};

struct Screen {
	fed: usize,
	parser: vt100::Parser,
}

impl Screen {
	fn feed(&mut self, out: &SharedBuffer) {
		let text = out.text().unwrap();
		self.parser.process(&text.as_bytes()[self.fed..]);
		self.fed = text.len();
	}

	fn new(size: TerminalSize) -> Self {
		let (row_count, col_count) = dimension(size);
		Self {
			fed: 0,
			parser: vt100::Parser::new(row_count, col_count, SCROLLBACK_ROW_COUNT),
		}
	}

	fn resize(&mut self, size: TerminalSize) {
		let (row_count, col_count) = dimension(size);
		self.parser.set_size(row_count, col_count);
	}
}

struct SizeCheckRun {
	resized_list: Vec<Event>,
	screen: Screen,
}

fn dimension(size: TerminalSize) -> (NonZeroU16, NonZeroU16) {
	(
		NonZeroU16::new(size.rows).unwrap(),
		NonZeroU16::new(size.cols).unwrap(),
	)
}

#[test]
fn tty_final_screen_of_a_resized_run_equals_terminal_append() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((START.rows, START.cols)));
	let size = captured.size.clone();
	let out = captured.out.clone();
	let mut screen = Screen::new(START);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	resized_build(&mut log, &clock, &mut || {
		size.set(Some(RESIZED));
		screen.feed(&out);
		screen.resize(RESIZED);
	});
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	screen.feed(&out);
	let line_list = terminal_append(&run_dir);
	assert_eq!(
		history(&mut screen.parser),
		row_list(&line_list, RESIZED.cols)
	);
	assert_eq!(line_list.len(), 19, "{line_list:?}");
	assert!(
		event_list(&run_dir)
			.unwrap()
			.contains(&Event::Resized(RESIZED))
	);
}

fn terminal_append(run_dir: &Path) -> Vec<String> {
	let append = Append::new(
		Box::new(Plain::new(&THEME)),
		false,
		Sink::RunLog,
		LineShape::Terminal,
	);
	let mut solo = Solo::in_dir(append, run_dir);
	recorded(run_dir)
		.unwrap()
		.iter()
		.flat_map(|record| solo.apply(record).0)
		.flat_map(|(_, text)| text.lines().map(str::to_owned).collect::<Vec<_>>())
		.collect()
}

fn row_list(line_list: &[String], col_count: u16) -> Vec<String> {
	line_list
		.iter()
		.flat_map(|wrapped| wrapped_row_list(wrapped, usize::from(col_count)))
		.collect()
}

#[test]
fn tty_final_screen_with_color_and_partial_equals_terminal_append() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (run_dir, live_out) = colored_partial_run(&root);
	let mut screen = Screen::new(PARTIAL_RUN);
	screen.parser.process(live_out.as_bytes());
	let line_list = terminal_append(&run_dir);
	let history_row_list = history(&mut screen.parser);
	assert_eq!(history_row_list, row_list(&line_list, PARTIAL_RUN.cols));
	assert_eq!(line_list.len(), 13, "{line_list:?}");
	assert!(
		history_row_list.iter().all(|row| !row.contains("[=> ]")),
		"{history_row_list:?}"
	);
	assert!(live_out.contains("\x1b[36mBuilding\x1b[0m [=> ] 8/8"));
	assert!(live_out.contains("\x1b[32m\x1b[1mCompiling\x1b[0m crate-8"));
}

#[test]
fn replay_byte_stream_equals_live_with_color_and_partial() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (run_dir, live_out) = colored_partial_run(&root);
	let mut replay = captured(Some((PARTIAL_RUN.rows, PARTIAL_RUN.cols)));
	render_run(&run_dir, &mut replay.stdio, TTY, false, &|| false).unwrap();
	assert_eq!(replay.out.text().unwrap(), live_out);
	assert_eq!(replay.err.text().unwrap(), "");
}

fn size_check_run(mode: Mode, checked: TerminalSize) -> SizeCheckRun {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((CHECK_START.rows, CHECK_START.cols)));
	let size = captured.size.clone();
	let out = captured.out.clone();
	let mut screen = Screen::new(CHECK_START);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		mode,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	for index in 1..=CHECK_LINE_COUNT {
		clock.advance(SIZE_POLL_INTERVAL);
		log.output(
			clock.now(),
			build,
			Stream::Stdout,
			line(&format!("line {index}")),
		)
		.unwrap();
	}
	log.flush().unwrap();
	screen.feed(&out);
	size.set(Some(checked));
	screen.resize(checked);
	log.check_size(clock.now()).unwrap();
	log.flush().unwrap();
	screen.feed(&out);
	let resized_list = event_list(log.run_dir())
		.unwrap()
		.into_iter()
		.filter(|event| matches!(event, Event::Resized(_)))
		.collect();
	SizeCheckRun {
		resized_list,
		screen,
	}
}

#[test]
fn size_check_redraws_without_output() {
	let run = size_check_run(TTY, CHECKED);
	let window_line_list = (4..=CHECK_LINE_COUNT).map(|index| format!("line {index}"));
	let expected: Vec<String> = iter::once("RUN  build      0s".to_owned())
		.chain(window_line_list)
		.collect();
	assert_eq!(visible(&run.screen.parser), expected);
	assert_eq!(run.resized_list, [Event::Resized(CHECKED)]);
}

#[test]
fn size_check_without_change_records_nothing() {
	let run = size_check_run(TTY, CHECK_START);
	assert!(run.resized_list.is_empty(), "{:?}", run.resized_list);
}

#[test]
fn size_check_without_window_records_nothing() {
	let run = size_check_run(PLAIN, CHECKED);
	assert!(run.resized_list.is_empty(), "{:?}", run.resized_list);
}
