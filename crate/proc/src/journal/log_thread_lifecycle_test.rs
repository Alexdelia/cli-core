use super::{LOG_THREAD_PANICKED, QUEUE_BYTE_LIMIT, log_thread};
use crate::error::ProcError;
use crate::test_support::child_chunk::child_chunk;
use crate::test_support::closed::closed;
use crate::test_support::gate::Gate;
use crate::test_support::journal_feed::{held_budget, passed};
use crate::test_support::panicking_writer::PanickingWriter;
use crate::test_support::reserved::reserved;
use crate::test_support::run_input::{PLAIN, header, stdio};
use std::io;
use std::mem::discriminant;
use std::panic::{self, AssertUnwindSafe};
use std::thread;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::private_root::private_root;
use ui::test_support::recorded::{event_list, recorded};
use ui::test_support::run_input::{at, task_start};
use ui::{ChildLine, Event, EventLog, Stream, TaskId, TaskOutcome, label, resource};

const SENT_OUTPUT_COUNT: usize = 10_000;

const QUEUED_OUTPUT_COUNT: usize = 50;

fn output_line_count(event_list: &[Event]) -> usize {
	let output = Event::TaskOutput {
		line: ChildLine::new("x"),
		stream: Stream::Stdout,
	};
	event_list
		.iter()
		.filter(|event| discriminant(*event) == discriminant(&output))
		.count()
}

#[test]
fn log_thread_flushes_after_draining() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let gate = Gate::holding(b"\"seq\":1,");
	let held = gate.clone();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open_with(&mut stdio, &root, header(), PLAIN, at(0), &move |_| {
		Ok(Box::new(held.clone()))
	})
	.unwrap();
	thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		journal.info(at(1), None, vec![resource::label(label!("held"))]);
		gate.wait_entered();
		let id = journal.start(at(2), task_start(label!("build"))).unwrap();
		for _ in 0..QUEUED_OUTPUT_COUNT {
			journal.output(
				at(3),
				id,
				child_chunk(Stream::Stdout, &["x"]),
				reserved(&journal, 1),
			);
		}
		gate.open();
		let _: TaskOutcome =
			closed(log_thread.close(at(4), Duration::from_millis(4), false, false)).unwrap();
	});
	let write_offset_list = gate.write_offset_list();
	let text = gate.text();
	assert_eq!(write_offset_list.len(), 5);
	assert_eq!(
		text.get(write_offset_list[2]..write_offset_list[3])
			.unwrap()
			.lines()
			.count(),
		QUEUED_OUTPUT_COUNT + 1
	);
}

#[test]
fn journal_send_never_waits() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let gate = Gate::default();
	let mut stdio = stdio(Box::new(gate.clone()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let outcome = thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.info(at(2), Some(id), vec![resource::label(label!("held"))]);
		gate.wait_entered();
		for _ in 0..SENT_OUTPUT_COUNT {
			journal.output(
				at(3),
				id,
				child_chunk(Stream::Stdout, &["x"]),
				reserved(&journal, 1),
			);
		}
		assert_eq!(recorded(&run_dir).unwrap().len(), 3);
		gate.open();
		journal.finish_task(at(4), id, passed(3));
		closed(log_thread.close(at(5), Duration::from_millis(5), false, false))
	});
	assert_eq!(outcome.unwrap(), TaskOutcome::Passed);
	assert_eq!(
		output_line_count(&event_list(&run_dir).unwrap()),
		SENT_OUTPUT_COUNT
	);
}

#[test]
fn start_after_close_is_log_broken() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let _: TaskOutcome =
			closed(log_thread.close(at(1), Duration::from_millis(1), false, false)).unwrap();
		assert_eq!(
			journal.start(at(2), task_start(label!("late"))),
			Err(ProcError::LogBroken)
		);
	});
}

#[test]
fn dropped_log_thread_writes_summary_and_cancels() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let cancel = CancellationToken::new();
	thread::scope(|scope| {
		let (journal, _log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		let _: TaskId = journal.start(at(1), task_start(label!("build"))).unwrap();
	});
	assert!(cancel.is_cancelled());
	let event_list = event_list(&run_dir).unwrap();
	assert_eq!(
		event_list[event_list.len().saturating_sub(2)..],
		[
			Event::TaskFinished {
				outcome: TaskOutcome::Failed,
				duration_ms: 0,
				exit: None,
			},
			Event::Summary {
				cached: None,
				failed: None,
				outcome: TaskOutcome::Failed,
				passed: 0,
				skipped: None,
				total: 1,
				duration_ms: 1,
				waiting: 0,
			},
		]
	);
}

#[test]
fn log_thread_panic_resurfaces_at_close_and_cancels() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(PanickingWriter::default()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let cancel = CancellationToken::new();
	let payload = panic::catch_unwind(AssertUnwindSafe(|| {
		thread::scope(|scope| {
			let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
			journal.info(at(1), None, vec![resource::label(label!("boom"))]);
			closed(log_thread.close(at(2), Duration::from_millis(2), false, false))
		})
	}))
	.unwrap_err();
	assert_eq!(payload.downcast_ref::<&str>(), Some(&LOG_THREAD_PANICKED));
	assert!(cancel.is_cancelled());
}

#[test]
fn failed_closing_ends_the_task_failed() {
	held_budget(|_journal, log_thread, gate| {
		let closing = log_thread.close(at(2), Duration::from_millis(2), false, false);
		assert!(closing.fail());
		gate.open();
		assert_eq!(closed(closing).unwrap(), TaskOutcome::Failed);
	});
}

#[test]
fn close_marked_failed_ends_the_task_failed() {
	held_budget(|_journal, log_thread, gate| {
		let closing = log_thread.close(at(2), Duration::from_millis(2), true, false);
		gate.open();
		assert_eq!(closed(closing).unwrap(), TaskOutcome::Failed);
	});
}
