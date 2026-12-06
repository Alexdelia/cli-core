use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::Clock as _;

use crate::console::Mode;
use crate::event::{ChildLine, Stream, TaskId, TaskOutcome, TerminalSize};
use crate::event_log::EventLog;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, task_end};
use crate::test_support::preset_mode::TTY;
use crate::test_support::run_input::task_start;
use crate::{label, prose};

pub(super) const LONG_RUN_LINE_COUNT: usize = 400;

pub(super) fn live_run(
	root: &Path,
	mode: Mode,
	size: Option<(u16, u16)>,
) -> (PathBuf, String, String) {
	let mut captured = captured(size);
	let resize = captured.size.clone();
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		root,
		header(),
		mode,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	for index in 0_u32..12 {
		clock.advance(Duration::from_millis(30));
		if index == 6 {
			resize.set(Some(TerminalSize { cols: 30, rows: 4 }));
		}
		log.output(
			clock.now(),
			build,
			Stream::Stdout,
			ChildLine::new(format!("line {index} {}", "x".repeat(40))),
		)
		.unwrap();
	}
	clock.advance(Duration::from_millis(60));
	log.tick(clock.now(), Some(build)).unwrap();
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Failed, Duration::from_millis(360)),
	)
	.unwrap();
	log.warn(clock.now(), None, prose!("careful")).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	(
		run_dir,
		captured.out.text().unwrap(),
		captured.err.text().unwrap(),
	)
}

pub(super) fn long_run(root: &Path) -> (PathBuf, String) {
	let mut captured = captured(Some((8, 40)));
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	for index in 0..LONG_RUN_LINE_COUNT {
		log.output(
			clock.now(),
			build,
			Stream::Stdout,
			ChildLine::new(format!("line {index} {}", "x".repeat(1000))),
		)
		.unwrap();
	}
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Passed, Duration::from_millis(1)),
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	(run_dir, captured.out.text().unwrap())
}
