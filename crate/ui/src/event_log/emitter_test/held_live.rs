use std::fs;
use std::num::NonZeroU16;
use std::time::Duration;

use clock::Clock as _;

use crate::event::{ChildExit, Event, Stream, TaskId, TaskOutcome};
use crate::event_log::sink_writer::HELD_CONSOLE_LIMIT;
use crate::event_log::{EventLog, TaskEnd};
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::{captured, closed_stdout};
use crate::test_support::emit_input::{clock, header, line};
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::event_list;
use crate::test_support::run_input::task_start;
use crate::test_support::screen::{SCROLLBACK_ROW_COUNT, cursor_hidden};
use crate::{label, prose, resource};

const ROW_COUNT: u16 = 10;
const COL_COUNT: u16 = 80;
const CHILD_BYTE_LIST: &[u8] = b"\x1b[1mhi\x1b[0m\r\n\xff";

fn shown(text: &[u8]) -> String {
	let mut parser = vt100::Parser::new(
		NonZeroU16::new(ROW_COUNT).unwrap(),
		NonZeroU16::new(COL_COUNT).unwrap(),
		SCROLLBACK_ROW_COUNT,
	);
	parser.process(text);
	parser.screen().contents()
}

#[test]
fn held_live_region_stays_erased_while_the_child_draws() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = captured(Some((ROW_COUNT, COL_COUNT)));
	let clock = clock();
	let mut log = EventLog::open(
		&mut live.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let front = TaskId(0);
	log.task(clock.now(), front, task_start(label!("front")))
		.unwrap();
	log.flush().unwrap();
	log.hold_live(clock.now()).unwrap();
	log.flush().unwrap();
	let erased = live.out.text().unwrap();
	assert_eq!(shown(erased.as_bytes()), "");
	clock.advance(Duration::from_secs(2));
	log.output(clock.now(), front, Stream::Stdout, line("hi"))
		.unwrap();
	log.tick(clock.now(), Some(front)).unwrap();
	log.draw(CHILD_BYTE_LIST).unwrap();
	log.flush().unwrap();
	let mut expected = erased.into_bytes();
	expected.extend_from_slice(CHILD_BYTE_LIST);
	assert_eq!(live.out.byte_string(), expected);
	log.release_live(clock.now()).unwrap();
	log.flush().unwrap();
	let released = String::from_utf8_lossy(&live.out.byte_string()).into_owned();
	assert!(shown(released.as_bytes()).contains("front"), "{released:?}");
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert!(event_list(&run_dir).unwrap().iter().any(|event| matches!(
		event,
		Event::TaskOutput {
			line: _line,
			stream: _stream
		}
	)));
}

#[test]
fn release_shows_the_cursor_the_child_hid() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = captured(Some((ROW_COUNT, COL_COUNT)));
	let clock = clock();
	let mut log = EventLog::open(
		&mut live.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.hold_live(clock.now()).unwrap();
	log.draw(b"\x1b[?25l\x1b[?7l").unwrap();
	assert!(cursor_hidden(&live.out.byte_string()));
	log.release_live(clock.now()).unwrap();
	log.flush().unwrap();
	let shown = live.out.byte_string();
	assert!(!cursor_hidden(&shown));
	assert!(shown.ends_with(b"\x1b[?7h\x1b[?25h"), "{shown:?}");
}

#[test]
fn draw_without_a_live_region_writes_each_byte_as_it_came() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut plain = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut plain.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.hold_live(clock.now()).unwrap();
	log.draw(CHILD_BYTE_LIST).unwrap();
	log.release_live(clock.now()).unwrap();
	log.flush().unwrap();
	assert_eq!(plain.out.byte_string(), CHILD_BYTE_LIST);
}

#[test]
fn draw_on_a_closed_stdout_fails_the_sink() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (mut stdio, _err) = closed_stdout();
	let clock = clock();
	let mut log = EventLog::open(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	assert!(log.draw(CHILD_BYTE_LIST).is_err());
}

#[test]
fn line_finished_while_held_is_drawn_at_release() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = captured(Some((ROW_COUNT, COL_COUNT)));
	let clock = clock();
	let mut log = EventLog::open(
		&mut live.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let beside = TaskId(0);
	log.task(clock.now(), beside, task_start(label!("beside")))
		.unwrap();
	log.hold_live(clock.now()).unwrap();
	log.flush().unwrap();
	let held = live.out.byte_string().len();
	let end = TaskEnd {
		duration: Duration::ZERO,
		exit: Some(ChildExit::Code(0)),
		outcome: TaskOutcome::Passed,
	};
	log.finish_task(clock.now(), beside, end).unwrap();
	log.draw(CHILD_BYTE_LIST).unwrap();
	log.flush().unwrap();
	assert_eq!(&live.out.byte_string()[held..], CHILD_BYTE_LIST);
	log.release_live(clock.now()).unwrap();
	log.flush().unwrap();
	let released = live.out.byte_string()[held.saturating_add(CHILD_BYTE_LIST.len())..].to_vec();
	let shown_once = String::from_utf8_lossy(&released).matches("beside").count();
	assert_eq!(shown_once, 1, "{released:?}");
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	let run_log = fs::read_to_string(run_dir.join("run.log")).unwrap();
	assert!(run_log.contains("beside"), "{run_log:?}");
}

fn finished_after(drawn: &[u8]) -> Vec<u8> {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut plain = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut plain.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let front = TaskId(0);
	log.task(clock.now(), front, task_start(label!("front")))
		.unwrap();
	log.hold_live(clock.now()).unwrap();
	log.draw(drawn).unwrap();
	log.draw(b"").unwrap();
	log.release_live(clock.now()).unwrap();
	let end = TaskEnd {
		duration: Duration::ZERO,
		exit: Some(ChildExit::Code(0)),
		outcome: TaskOutcome::Passed,
	};
	log.finish_task(clock.now(), front, end).unwrap();
	log.flush().unwrap();
	plain.out.byte_string()
}

#[test]
fn line_left_open_by_the_child_ends_before_the_next_line() {
	let open = finished_after(b"prompt> ");
	assert!(open.starts_with(b"prompt> \r\nOK"), "{open:?}");
	let ended = finished_after(b"done\r\n");
	assert!(ended.starts_with(b"done\r\nOK"), "{ended:?}");
}

fn numbered_warning(index: usize) -> String {
	format!("warning: {index}\n")
}

#[test]
fn held_console_beyond_limit_drops_and_counts() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut plain = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut plain.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.hold_live(clock.now()).unwrap();
	for index in 0..HELD_CONSOLE_LIMIT.saturating_add(3) {
		let number = resource::number(u64::try_from(index).unwrap());
		log.warn(clock.now(), None, prose!("{}", number)).unwrap();
	}
	log.flush().unwrap();
	assert_eq!(plain.err.text().unwrap(), "");
	log.release_live(clock.now()).unwrap();
	log.flush().unwrap();
	let mut expected: String = (0..HELD_CONSOLE_LIMIT).map(numbered_warning).collect();
	expected.push_str("warning: 3 lines dropped while the terminal was handed over\n");
	assert_eq!(plain.err.text().unwrap(), expected);
}

#[test]
fn dropped_multi_line_entry_counts_every_line() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut plain = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut plain.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.hold_live(clock.now()).unwrap();
	for _ in 0..HELD_CONSOLE_LIMIT {
		log.warn(clock.now(), None, prose!("held")).unwrap();
	}
	log.warn(clock.now(), None, prose!("first\nsecond\nthird"))
		.unwrap();
	log.release_live(clock.now()).unwrap();
	log.flush().unwrap();
	let shown = plain.err.text().unwrap();
	assert!(shown.ends_with("warning: 3 lines dropped while the terminal was handed over\n"));
}
