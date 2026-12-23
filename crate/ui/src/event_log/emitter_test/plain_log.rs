use std::fs;
use std::time::Duration;

use clock::{Clock as _, ManualClock};

use crate::event::{Stream, TaskId, TaskOutcome};
use crate::event_log::{EventLog, TaskStart};
use crate::resource::Command;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, line, task_end};
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::task_start;
use crate::{label, prose, resource};

fn failed_cargo_build(log: &mut EventLog<'_>, clock: &ManualClock) {
	let build = TaskId(0);
	log.task(
		clock.now(),
		build,
		TaskStart {
			command: Some(Command::from(&["cargo", "build"][..])),
			..task_start(label!("build"))
		},
	)
	.unwrap();
	log.output(
		clock.now(),
		build,
		Stream::Stdout,
		line("10%\r100% \x1b[31mdone\x1b[0m"),
	)
	.unwrap();
	log.output(clock.now(), build, Stream::Stderr, line("warning"))
		.unwrap();
	clock.advance(Duration::from_millis(5));
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Failed, Duration::from_millis(5)),
	)
	.unwrap();
	log.error(
		clock.now(),
		Some(build),
		prose!("{} failed", resource::label(label!("build"))),
	)
	.unwrap();
}

#[test]
fn run_file_holds_plain_projection() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	failed_cargo_build(&mut log, &clock);
	let run_dir = log.run_dir().to_path_buf();
	let log_path = run_dir.join("build.log");
	assert_eq!(log.log_path(TaskId(0)), Some(log_path.as_path()));
	assert_eq!(
		log.finish(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Failed
	);
	assert_eq!(
		fs::read_to_string(&log_path).unwrap(),
		"100% done\nwarning\n"
	);
	let block = format!(
		"build $ cargo build\nbuild | 100% done\nbuild | warning\nbuild = {}\nKO build cargo build 5ms\n",
		log_path.display()
	);
	let summary_line = "KO 0|1/1 5ms\n";
	assert_eq!(
		fs::read_to_string(run_dir.join("run.log")).unwrap(),
		format!("{block}error: build failed\n{summary_line}")
	);
	assert_eq!(
		captured.out.text().unwrap(),
		format!("{block}{summary_line}")
	);
	assert_eq!(captured.err.text().unwrap(), "error: build failed\n");
}

#[test]
fn emit_failure_tail_without_size_shows_every_line() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	for index in 0_u32..5 {
		log.output(
			clock.now(),
			build,
			Stream::Stdout,
			line(&format!("l{index}")),
		)
		.unwrap();
	}
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Failed, Duration::ZERO),
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let text = captured.out.text().unwrap();
	assert!(
		text.starts_with(&format!(
			"build $\nbuild | l0\nbuild | l1\nbuild | l2\nbuild | l3\nbuild | l4\nbuild = {}/build.log\nKO build 0ms\n",
			run_dir.display()
		)),
		"{text:?}"
	);
}

#[test]
fn failure_tail_plain_equals_task_log_end() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	for index in 1_u32..=600 {
		let colored = format!("\x1b[3{}mline {index}\x1b[0m tail", index % 8);
		log.output(clock.now(), build, Stream::Stdout, line(&colored))
			.unwrap();
	}
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Failed, Duration::ZERO),
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let run_log = fs::read_to_string(run_dir.join("run.log")).unwrap();
	let task_log = fs::read_to_string(run_dir.join("build.log")).unwrap();
	assert!(!run_log.contains('\x1b') && !task_log.contains('\x1b'));
	let block_list: Vec<&str> = run_log
		.lines()
		.skip_while(|text| *text != "build $")
		.skip(1)
		.take(500)
		.filter_map(|text| text.strip_prefix("build | "))
		.collect();
	let task_line_list: Vec<&str> = task_log.lines().collect();
	assert_eq!(task_line_list.len(), 600);
	assert_eq!(block_list, task_line_list[100..]);
	assert_eq!(block_list[0], "line 101 tail");
}
