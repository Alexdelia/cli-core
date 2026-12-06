use std::num::NonZeroU16;

use clock::Clock as _;

use crate::event::{Stream, TaskId};
use crate::event_log::EventLog;
use crate::label;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, line};
use crate::test_support::preset_mode::TTY;
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::event_list;
use crate::test_support::run_input::task_start;
use crate::test_support::screen::SCROLLBACK_ROW_COUNT;

const ROW_COUNT: u16 = 10;
const COL_COUNT: u16 = 80;

#[test]
fn hand_over_erases_the_live_frame_and_records_nothing() {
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
	let commit = TaskId(0);
	log.task(clock.now(), commit, task_start(label!("commit")))
		.unwrap();
	log.output(clock.now(), commit, Stream::Stdout, line("staged"))
		.unwrap();
	log.flush().unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let recorded_before = event_list(&run_dir).unwrap();
	log.hand_over(clock.now()).unwrap();
	assert_eq!(event_list(&run_dir).unwrap(), recorded_before);
	drop(log);
	let mut parser = vt100::Parser::new(
		NonZeroU16::new(ROW_COUNT).unwrap(),
		NonZeroU16::new(COL_COUNT).unwrap(),
		SCROLLBACK_ROW_COUNT,
	);
	let live_text = live.out.text().unwrap();
	let handed_end = live_text.rfind("\x1b[J").unwrap().saturating_add(3);
	let handed_text = live_text.get(..handed_end).unwrap();
	parser.process(handed_text.as_bytes());
	assert_eq!(parser.screen().contents(), "");
}
