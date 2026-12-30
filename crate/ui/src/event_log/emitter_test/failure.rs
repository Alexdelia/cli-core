use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

use clock::Clock as _;

use crate::console::{Stdio, Terminal};
use crate::event::{Stream, TaskId, TaskOutcome, TerminalSize};
use crate::event_log::EventLog;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{
	SIZE_POLL_INTERVAL, clock, header, oversized_line, task_end, unwritten_log,
};
use crate::test_support::event_name::event_name_list;
use crate::test_support::failing_writer::{FailingWriter, failing_event_opener};
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::task_start;
use crate::test_support::shared_buffer::SharedBuffer;
use crate::test_support::transient_writer::TransientWriter;
use crate::{label, prose, resource};

#[test]
fn lost_log_is_told_once_and_the_run_goes_on() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&failing_event_opener(1),
	)
	.unwrap();
	assert!(!log.is_broken());
	let loss = unwritten_log(log.run_dir());
	log.info(clock.now(), None, vec![resource::label(label!("docker"))])
		.unwrap();
	log.flush().unwrap();
	assert!(log.is_broken());
	assert_eq!(captured.err.text().unwrap(), format!("warning: {loss}\n"));
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Passed, Duration::ZERO),
	)
	.unwrap();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Passed
	);
	assert_eq!(captured.err.text().unwrap(), format!("warning: {loss}\n"));
	assert_eq!(
		captured.out.text().unwrap(),
		"info: docker\nOK build 0ms\nOK 1|0/1 0ms\n"
	);
}

#[test]
fn line_larger_than_the_buffer_loses_a_full_log_at_once() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&failing_event_opener(1),
	)
	.unwrap();
	log.output(clock.now(), TaskId(0), Stream::Stdout, oversized_line())
		.unwrap();
	assert!(log.is_broken());
}

#[test]
fn log_lost_at_the_end_is_told_before_the_final_line() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let console = SharedBuffer::default();
	let mut stdio = Stdio::new(
		Box::new(console.clone()),
		Box::new(console.clone()),
		Terminal::default(),
	);
	let clock = clock();
	let mut log = EventLog::open_with(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&failing_event_opener(1),
	)
	.unwrap();
	let loss = unwritten_log(log.run_dir());
	log.info(clock.now(), None, vec![resource::label(label!("docker"))])
		.unwrap();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	assert_eq!(
		console.text().unwrap(),
		format!("info: docker\nwarning: {loss}\nOK 0|0/0 0ms\n")
	);
}

#[test]
fn lost_log_is_not_written_again_once_there_is_space() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let accepted = SharedBuffer::default();
	let event_opener = {
		let opened = accepted.clone();
		move |_: &Path| -> io::Result<Box<dyn Write + Send>> {
			Ok(Box::new(TransientWriter::failing_once_at(
				1,
				opened.clone(),
			)))
		}
	};
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&event_opener,
	)
	.unwrap();
	log.task(clock.now(), TaskId(1), task_start(label!("build")))
		.unwrap();
	log.flush().unwrap();
	let kept = accepted.text().unwrap();
	log.info(clock.now(), None, Vec::new()).unwrap();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	assert_eq!(accepted.text().unwrap(), kept);
}

#[test]
fn stdout_failure_silences_the_console_stream_pair_and_disk_continues() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let err = SharedBuffer::default();
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(err.clone()),
		Terminal::default(),
	);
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
	log.info(clock.now(), None, vec![resource::label(label!("docker"))])
		.unwrap();
	let error = log.flush().unwrap_err();
	assert_eq!(error.to_string(), "cannot write output: no storage space");
	log.warn(clock.now(), None, prose!("slow")).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	assert_eq!(err.text().unwrap(), "");
	assert_eq!(
		fs::read_to_string(run_dir.join("run.log")).unwrap(),
		"info: docker\nwarning: slow\nOK 0|0/0 0ms\n"
	);
	assert_eq!(
		event_name_list(&run_dir).last().map(String::as_str),
		Some("summary")
	);
}

#[test]
fn resize_goes_on_without_a_log() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((24, 80)));
	let size = captured.size.clone();
	let clock = clock();
	let mut log = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		&failing_event_opener(0),
	)
	.unwrap();
	assert!(log.is_broken());
	let wider = TerminalSize {
		cols: 100,
		rows: 30,
	};
	size.set(Some(wider));
	clock.advance(SIZE_POLL_INTERVAL);
	log.info(clock.now(), None, Vec::new()).unwrap();
	assert_eq!(log.size(), Some(wider));
}
