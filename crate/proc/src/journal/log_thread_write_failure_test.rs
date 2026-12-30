use super::{QUEUE_BYTE_LIMIT, log_thread};
use crate::test_support::block_on::block_on;
use crate::test_support::cancelled::wait_cancelled;
use crate::test_support::child_chunk::child_chunk;
use crate::test_support::closed::closed;
use crate::test_support::journal_feed::{OVERSIZED_LINE_LEN, passed};
use crate::test_support::reserved::reserved;
use crate::test_support::run_input::{PLAIN, header, stdio};
use std::io;
use std::path::Path;
use std::thread;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::failing_writer::{FailingWriter, recording_event_opener};
use ui::test_support::private_root::private_root;
use ui::test_support::recorded::event_list;
use ui::test_support::run_input::{at, task_start};
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{
	ChildExit, Event, EventLog, Stdio, Stream, TaskEnd, TaskOutcome, Terminal, TransformId, decode,
	label, prose, resource,
};

fn told_loss(run_dir: &Path) -> String {
	format!(
		"warning: cannot write run log in {run_dir}: no storage space, the run goes on without it\n",
		run_dir = run_dir.display()
	)
}

#[test]
fn run_goes_on_without_its_log_and_says_so_once() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let accepted = SharedBuffer::default();
	let (out, err) = (SharedBuffer::default(), SharedBuffer::default());
	let mut stdio = Stdio::new(
		Box::new(out.clone()),
		Box::new(err.clone()),
		Terminal::default(),
	);
	let log = EventLog::open_with(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		&recording_event_opener(1, accepted.clone()),
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let cancel = CancellationToken::new();
	let closed = thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		let build = journal.start(at(1), task_start(label!("build"))).unwrap();
		block_on(journal.flushed());
		assert_eq!(err.text().unwrap(), told_loss(&run_dir));
		journal.finish_task(at(2), build, passed(1));
		journal.log_failed(at(2), io::ErrorKind::ReadOnlyFilesystem.into());
		journal.info(at(3), None, vec![resource::label(label!("late"))]);
		let test = journal.start(at(4), task_start(label!("test"))).unwrap();
		journal.finish_task(at(5), test, passed(1));
		closed(log_thread.close(at(5), Duration::from_millis(5), false, false))
	});
	assert_eq!(closed.unwrap(), TaskOutcome::Passed);
	assert!(!cancel.is_cancelled());
	assert_eq!(err.text().unwrap(), told_loss(&run_dir));
	assert_eq!(
		out.text().unwrap(),
		"OK build 1ms\ninfo: late\nOK test 1ms\nOK 2|0/2 5ms\n"
	);
	let seq_list: Vec<u64> = accepted
		.text()
		.unwrap()
		.lines()
		.map(|line| decode(line).unwrap().seq)
		.collect();
	assert_eq!(seq_list, [0]);
}

#[test]
fn log_lost_inside_a_chunk_keeps_the_rest_of_the_chunk() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let out = SharedBuffer::default();
	let mut stdio = stdio(Box::new(out.clone()));
	let log = EventLog::open_with(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		&recording_event_opener(1, SharedBuffer::default()),
	)
	.unwrap();
	let closed = thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let build = journal.start(at(1), task_start(label!("build"))).unwrap();
		let oversized = "x".repeat(OVERSIZED_LINE_LEN);
		journal.output(
			at(2),
			build,
			child_chunk(Stream::Stdout, &[&oversized, "rest"]),
			reserved(&journal, OVERSIZED_LINE_LEN + 4),
		);
		journal.finish_task(
			at(3),
			build,
			TaskEnd {
				outcome: TaskOutcome::Failed,
				..passed(1)
			},
		);
		closed(log_thread.close(at(3), Duration::from_millis(3), false, false))
	});
	assert_eq!(closed.unwrap(), TaskOutcome::Failed);
	assert!(out.text().unwrap().contains("build | rest\n"));
}

const fn passed_summary() -> Event {
	Event::Summary {
		cached: None,
		duration_ms: 5,
		failed: None,
		outcome: TaskOutcome::Passed,
		passed: 2,
		skipped: None,
		total: 2,
		waiting: 0,
	}
}

#[test]
fn console_failure_keeps_disk_and_cancels() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let err = SharedBuffer::default();
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(err.clone()),
		Terminal::default(),
	);
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let cancel = CancellationToken::new();
	let closed = thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		let build = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.finish_task(at(2), build, passed(1));
		wait_cancelled(&cancel);
		journal.warn(at(3), None, prose!("slow"));
		let test = journal.start(at(3), task_start(label!("test"))).unwrap();
		journal.finish_task(at(4), test, passed(1));
		closed(log_thread.close(at(5), Duration::from_millis(5), false, false))
	});
	let error = closed.unwrap_err();
	assert_eq!(error.to_string(), "cannot write output: no storage space");
	assert_eq!(err.text().unwrap(), "");
	let event_list = event_list(&run_dir).unwrap();
	assert_eq!(
		event_list[event_list.len().saturating_sub(3)..],
		[
			Event::TaskStarted {
				label: label!("test"),
				command: None,
				transform: vec![TransformId::Default],
				invocation: None,
			},
			Event::TaskFinished {
				outcome: TaskOutcome::Passed,
				duration_ms: 1,
				exit: Some(ChildExit::Code(0)),
			},
			passed_summary(),
		]
	);
}

#[test]
fn summary_write_failure_is_the_close_error() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(io::sink()),
		Terminal::default(),
	);
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let cancel = CancellationToken::new();
	let closed = thread::scope(|scope| {
		let (_journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		closed(log_thread.close(at(1), Duration::from_millis(1), false, false))
	});
	assert_eq!(
		closed.unwrap_err().to_string(),
		"cannot write output: no storage space"
	);
}
