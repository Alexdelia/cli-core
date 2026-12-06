use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::{Clock as _, ManualClock};

use super::screen::PARTIAL_RUN;
use crate::event::{Stream, TaskId, TaskOutcome};
use crate::event_log::EventLog;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{SIZE_POLL_INTERVAL, clock, header, line, task_end};
use crate::test_support::preset_mode::TTY;
use crate::test_support::run_input::task_start;
use crate::{label, prose, resource};

pub(super) fn resized_build(log: &mut EventLog<'_>, clock: &ManualClock, resize: &mut dyn FnMut()) {
	log.info(clock.now(), None, vec![resource::label(label!("docker"))])
		.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	for index in 1_u32..=12 {
		clock.advance(SIZE_POLL_INTERVAL);
		if index == 3 {
			resize();
		}
		log.output(
			clock.now(),
			build,
			Stream::Stdout,
			line(&format!("line {index}")),
		)
		.unwrap();
	}
	log.warn(
		clock.now(),
		Some(build),
		prose!("slow {}", resource::label(label!("build"))),
	)
	.unwrap();
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Failed, Duration::from_millis(600)),
	)
	.unwrap();
	let check = TaskId(1);
	log.task(clock.now(), check, task_start(label!("check")))
		.unwrap();
	log.finish_task(
		clock.now(),
		check,
		task_end(TaskOutcome::Passed, Duration::from_millis(3)),
	)
	.unwrap();
}

fn colored_build(log: &mut EventLog<'_>, clock: &ManualClock, build: TaskId) {
	for index in 1_u32..=8 {
		clock.advance(Duration::from_millis(30));
		log.output(
			clock.now(),
			build,
			Stream::Stderr,
			line(&format!("\x1b[1;32mCompiling\x1b[0m crate-{index}")),
		)
		.unwrap();
		clock.advance(Duration::from_millis(30));
		log.partial(
			clock.now(),
			build,
			Stream::Stderr,
			line(&format!("\x1b[36mBuilding\x1b[0m [=> ] {index}/8")),
		)
		.unwrap();
	}
	clock.advance(Duration::from_millis(60));
	log.tick(clock.now(), Some(build)).unwrap();
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Failed, Duration::from_millis(540)),
	)
	.unwrap();
}

pub(super) fn colored_partial_run(root: &Path) -> (PathBuf, String) {
	let mut captured = captured(Some((PARTIAL_RUN.rows, PARTIAL_RUN.cols)));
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
	colored_build(&mut log, &clock, build);
	let check = TaskId(1);
	log.task(clock.now(), check, task_start(label!("check")))
		.unwrap();
	clock.advance(Duration::from_millis(60));
	log.partial(clock.now(), check, Stream::Stdout, line("\x1b[33m50%"))
		.unwrap();
	log.finish_task(
		clock.now(),
		check,
		task_end(TaskOutcome::Passed, Duration::from_millis(60)),
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	(run_dir, captured.out.text().unwrap())
}
