use std::num::NonZeroU16;
use std::time::Duration;

use clock::{Clock as _, ManualClock};

use crate::event::{Event, TaskId, TaskOutcome, TerminalSize};
use crate::event_log::{EventLog, render_run};
use crate::label;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, task_end};
use crate::test_support::preset_mode::TTY;
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::recorded;
use crate::test_support::run_input::task_start;
use crate::test_support::screen::{history_in, visible};
use crate::test_support::shared_buffer::SharedBuffer;

const SIZE: TerminalSize = TerminalSize { cols: 40, rows: 6 };

fn shown(byte_list: &[u8]) -> Vec<String> {
	let mut parser = vt100::Parser::new(
		NonZeroU16::new(SIZE.rows).unwrap(),
		NonZeroU16::new(SIZE.cols).unwrap(),
		0,
	);
	parser.process(byte_list);
	visible(&parser)
}

fn silent_build(
	log: &mut EventLog<'_>,
	clock: &ManualClock,
	out: &SharedBuffer,
) -> Vec<Vec<String>> {
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	let mut shown_list = Vec::new();
	for _ in 0_u32..3 {
		clock.advance(Duration::from_secs(1));
		log.tick(clock.now(), None).unwrap();
		log.flush().unwrap();
		shown_list.push(shown(out.text().unwrap().as_bytes()));
	}
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Passed, Duration::from_secs(3)),
	)
	.unwrap();
	shown_list
}

#[test]
fn silent_task_elapsed_advances_with_each_run_tick_and_replay_equals_live() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = captured(Some((SIZE.rows, SIZE.cols)));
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
	let shown_list = silent_build(&mut log, &clock, &live.out);
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	assert_eq!(
		shown_list,
		[
			["RUN  build      1s"],
			["RUN  build      2s"],
			["RUN  build      3s"],
		]
	);
	let tick_task_list: Vec<Option<TaskId>> = recorded(&run_dir)
		.unwrap()
		.into_iter()
		.filter(|record| record.event == Event::Tick)
		.map(|record| record.task)
		.collect();
	assert_eq!(tick_task_list, [None, None, None]);
	let live_out = live.out.text().unwrap();
	let mut replay = captured(None);
	render_run(&run_dir, &mut replay.stdio, TTY, false, &|| false).unwrap();
	assert_eq!(replay.out.text().unwrap(), live_out);
	assert_eq!(
		history_in(SIZE, live_out.as_bytes()).unwrap(),
		["OK   build      3s", "OK   1|0/1      3s"]
	);
}
