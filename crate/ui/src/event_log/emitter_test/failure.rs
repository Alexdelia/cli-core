use std::fs;
use std::io::{self, Write};
use std::path::Path;

use clock::Clock as _;

use crate::console::{Stdio, Terminal};
use crate::event::{Stream, TaskId, TerminalSize, decode};
use crate::event_log::EventLog;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{
	SIZE_POLL_INTERVAL, STORAGE_FULL, clock, header, line, oversized_line,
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
fn append_failure_is_append_error() {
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
	let error = log
		.output(clock.now(), TaskId(0), Stream::Stdout, oversized_line())
		.unwrap_err();
	assert_eq!(error.to_string(), STORAGE_FULL);
}

#[test]
fn flush_failure_is_append_error() {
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
	log.info(clock.now(), None, Vec::new()).unwrap();
	assert_eq!(log.flush().unwrap_err().to_string(), STORAGE_FULL);
	assert!(log.is_broken());
}

#[test]
fn append_failure_marks_the_log_broken() {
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
	assert!(
		log.output(clock.now(), TaskId(0), Stream::Stdout, oversized_line())
			.is_err()
	);
	assert!(log.is_broken());
}

#[test]
fn finish_append_failure_is_append_error() {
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
	log.task(clock.now(), TaskId(1), task_start(label!("build")))
		.unwrap();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed())
			.unwrap_err()
			.to_string(),
		STORAGE_FULL
	);
}

#[test]
fn flush_failure_latches_the_log() {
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
	assert_eq!(log.flush().unwrap_err().to_string(), STORAGE_FULL);
	assert_eq!(
		log.info(clock.now(), None, Vec::new())
			.unwrap_err()
			.to_string(),
		STORAGE_FULL
	);
	let seq_list: Vec<u64> = accepted
		.text()
		.unwrap()
		.lines()
		.map(|record_line| decode(record_line).unwrap().seq)
		.collect();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed())
			.unwrap_err()
			.to_string(),
		STORAGE_FULL
	);
	assert_eq!(seq_list, [0]);
	assert_eq!(captured.out.text().unwrap(), "");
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
fn task_log_refused_is_sink_error() {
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
	fs::create_dir_all(log.run_dir().join("build.log")).unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	let error = log
		.output(clock.now(), build, Stream::Stdout, line("x"))
		.unwrap_err();
	assert!(
		error.to_string().starts_with("cannot write output: "),
		"{error}"
	);
}

#[test]
fn refused_task_log_is_skipped_after_its_failure() {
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
	fs::create_dir_all(log.run_dir().join("build.log")).unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	assert!(
		log.output(clock.now(), build, Stream::Stdout, line("x"))
			.is_err()
	);
	log.output(clock.now(), build, Stream::Stdout, line("y"))
		.unwrap();
	log.info(clock.now(), None, vec![resource::label(label!("docker"))])
		.unwrap();
	log.flush().unwrap();
	assert_eq!(captured.out.text().unwrap(), "info: docker\n");
}

#[test]
fn resize_on_a_broken_log_is_append_error() {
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
		&failing_event_opener(1),
	)
	.unwrap();
	log.info(clock.now(), None, Vec::new()).unwrap();
	assert_eq!(log.flush().unwrap_err().to_string(), STORAGE_FULL);
	size.set(Some(TerminalSize {
		cols: 100,
		rows: 30,
	}));
	clock.advance(SIZE_POLL_INTERVAL);
	let error = log.info(clock.now(), None, Vec::new()).unwrap_err();
	assert_eq!(error.to_string(), STORAGE_FULL);
}
