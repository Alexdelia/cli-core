use std::io;
use std::mem::discriminant;
use std::panic::{self, AssertUnwindSafe};
use std::pin::pin;
use std::thread;
use std::time::Duration;

use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::failing_writer::{FailingWriter, recording_event_opener};
use ui::test_support::private_root::private_root;
use ui::test_support::recorded::{event_list, recorded};
use ui::test_support::run_input::{at, task_start};
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{
	AskError, ChildExit, ChildLine, Event, EventLog, Level, Stdio, Stream, TaskEnd, TaskId,
	TaskOutcome, Terminal, TransformId, decode, label, prose, resource,
};

use super::log_thread::LogThread;
use super::{Journal, LOG_THREAD_PANICKED, QUEUE_BYTE_LIMIT, QueuePermit, log_thread};
use crate::error::ProcError;
use crate::test_support::block_on::block_on;
use crate::test_support::cancelled::wait_cancelled;
use crate::test_support::child_chunk::{child_chunk, partial_chunk};
use crate::test_support::closed::closed;
use crate::test_support::gate::Gate;
use crate::test_support::panicking_writer::PanickingWriter;
use crate::test_support::poll_once::poll_once;
use crate::test_support::reserved::reserved;
use crate::test_support::run_input::{PLAIN, header, stdio};

const SENT_OUTPUT_COUNT: usize = 10_000;
const QUEUED_OUTPUT_COUNT: usize = 50;
const OVERSIZED_LINE_LEN: usize = 1 << 20;
const BUDGET_LIMIT: usize = 10;

fn passed(millisecond: u64) -> TaskEnd {
	TaskEnd {
		outcome: TaskOutcome::Passed,
		duration: Duration::from_millis(millisecond),
		exit: Some(ChildExit::Code(0)),
	}
}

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

fn ordered_event_list() -> Vec<Event> {
	let output = |text: &str| Event::TaskOutput {
		stream: Stream::Stdout,
		line: ChildLine::new(text),
	};
	vec![
		Event::TaskStarted {
			label: label!("build"),
			command: None,
			transform: vec![TransformId::Default],
			invocation: None,
		},
		output("1"),
		output("2"),
		output("3"),
		Event::Tick,
		Event::Info(vec![resource::label(label!("cache"))]),
		Event::Warn(prose!("slow").into()),
		Event::Error(prose!("flaky").into()),
		Event::Debug {
			level: Level::Debug,
			target: "proc".to_owned(),
			message: "spawned".to_owned(),
		},
		Event::TaskFinished {
			outcome: TaskOutcome::Passed,
			duration_ms: 7,
			exit: Some(ChildExit::Code(0)),
		},
		Event::Summary {
			failed: None,
			outcome: TaskOutcome::Passed,
			passed: 1,
			total: 1,
			duration_ms: 9,
		},
	]
}

#[test]
fn journal_keeps_order_across_clones() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let outcome = thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let other = journal.clone();
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		other.output(
			at(2),
			id,
			child_chunk(Stream::Stdout, &["1", "2"]),
			reserved(&other, 2),
		);
		journal.output(
			at(3),
			id,
			child_chunk(Stream::Stdout, &["3"]),
			reserved(&journal, 1),
		);
		other.tick(at(4), id);
		journal.info(at(5), Some(id), vec![resource::label(label!("cache"))]);
		other.warn(at(6), None, prose!("slow"));
		journal.error(at(7), Some(id), prose!("flaky"));
		other.debug(at(7), Level::Debug, "proc".to_owned(), "spawned".to_owned());
		journal.finish_task(at(8), id, passed(7));
		closed(log_thread.close(at(9), Duration::from_millis(9), false, false))
	});
	assert_eq!(outcome.unwrap(), TaskOutcome::Passed);
	assert_eq!(event_list(&run_dir).unwrap()[1..], ordered_event_list()[..]);
}

#[test]
fn journal_ids_are_sequential_across_clones() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let id_list = thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let other = journal.clone();
		let id_list = [
			journal.start(at(1), task_start(label!("a"))).unwrap(),
			other.start(at(2), task_start(label!("b"))).unwrap(),
			journal.start(at(3), task_start(label!("c"))).unwrap(),
		];
		let _: TaskOutcome =
			closed(log_thread.close(at(4), Duration::from_millis(4), false, false)).unwrap();
		id_list
	});
	assert_eq!(id_list, [TaskId(0), TaskId(1), TaskId(2)]);
	let started = Event::TaskStarted {
		command: None,
		invocation: None,
		label: label!("build"),
		transform: Vec::new(),
	};
	let started_list: Vec<Option<TaskId>> = recorded(&run_dir)
		.unwrap()
		.into_iter()
		.filter(|record| discriminant(&record.event) == discriminant(&started))
		.map(|record| record.task)
		.collect();
	assert_eq!(
		started_list,
		[Some(TaskId(0)), Some(TaskId(1)), Some(TaskId(2))]
	);
}

#[test]
fn flush_error_breaks_the_log() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let accepted = SharedBuffer::default();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open_with(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		&recording_event_opener(1, accepted.clone()),
	)
	.unwrap();
	let cancel = CancellationToken::new();
	let closed = thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.output(
			at(2),
			id,
			child_chunk(Stream::Stdout, &["a", "b", "c"]),
			reserved(&journal, 3),
		);
		wait_cancelled(&cancel);
		journal.info(at(3), None, vec![resource::label(label!("late"))]);
		assert_eq!(
			journal.start(at(4), task_start(label!("test"))),
			Err(ProcError::LogBroken)
		);
		closed(log_thread.close(at(5), Duration::from_millis(5), false, false))
	});
	let error = closed.unwrap_err();
	assert_eq!(
		error.to_string(),
		"cannot append to the event log: no storage space"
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
fn append_error_inside_a_chunk_breaks_the_log_once() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open_with(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		&recording_event_opener(1, SharedBuffer::default()),
	)
	.unwrap();
	let cancel = CancellationToken::new();
	let closed = thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		let oversized = "x".repeat(OVERSIZED_LINE_LEN);
		journal.output(
			at(2),
			TaskId(0),
			child_chunk(Stream::Stdout, &[&oversized, "b"]),
			reserved(&journal, OVERSIZED_LINE_LEN + 1),
		);
		wait_cancelled(&cancel);
		closed(log_thread.close(at(3), Duration::from_millis(3), false, false))
	});
	assert_eq!(
		closed.unwrap_err().to_string(),
		"cannot append to the event log: no storage space"
	);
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
	assert_eq!(write_offset_list.len(), 4);
	assert_eq!(
		text.get(write_offset_list[2]..write_offset_list[3])
			.unwrap()
			.lines()
			.count(),
		QUEUED_OUTPUT_COUNT + 1
	);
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
			Event::Summary {
				failed: None,
				outcome: TaskOutcome::Passed,
				passed: 2,
				total: 2,
				duration_ms: 5,
			},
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
				failed: None,
				outcome: TaskOutcome::Failed,
				passed: 0,
				total: 1,
				duration_ms: 1,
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

fn held_budget<T>(check: impl FnOnce(&Journal, LogThread, &Gate) -> T) -> T {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let gate = Gate::default();
	let mut stdio = stdio(Box::new(gate.clone()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, CancellationToken::new(), BUDGET_LIMIT);
		let _: TaskId = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.info(at(1), None, vec![resource::label(label!("held"))]);
		gate.wait_entered();
		check(&journal, log_thread, &gate)
	})
}

#[test]
fn reserve_waits_until_applied() {
	held_budget(|journal, log_thread, gate| {
		let first = poll_once(pin!(journal.reserve(8))).unwrap();
		journal.output(
			at(2),
			TaskId(0),
			child_chunk(Stream::Stdout, &["12345678"]),
			first,
		);
		let mut second = pin!(journal.reserve(8));
		assert!(poll_once(second.as_mut()).is_none());
		gate.open();
		drop(block_on(second));
		let _: TaskOutcome =
			closed(log_thread.close(at(3), Duration::from_millis(3), false, false)).unwrap();
	});
}

#[test]
fn oversized_chunk_reserves_the_limit() {
	held_budget(|journal, log_thread, gate| {
		let whole = poll_once(pin!(journal.reserve(100)));
		assert!(whole.is_some());
		assert!(poll_once(pin!(journal.reserve(1))).is_none());
		drop(whole);
		assert!(poll_once(pin!(journal.reserve(BUDGET_LIMIT))).is_some());
		gate.open();
		let _: TaskOutcome =
			closed(log_thread.close(at(2), Duration::from_millis(2), false, false)).unwrap();
	});
}

fn waiting_for_a_full_budget(
	journal: &Journal,
	id: TaskId,
) -> impl Future<Output = QueuePermit> + 'static {
	journal.output(
		at(2),
		id,
		child_chunk(Stream::Stdout, &["0123456789"]),
		reserved(journal, BUDGET_LIMIT),
	);
	journal.reserve(1)
}

#[test]
fn abandon_releases_permits() {
	held_budget(|journal, log_thread, gate| {
		let mut waiting = pin!(waiting_for_a_full_budget(journal, TaskId(0)));
		assert!(poll_once(waiting.as_mut()).is_none());
		let closing = log_thread.close(at(3), Duration::from_millis(3), false, false);
		assert!(poll_once(waiting.as_mut()).is_none());
		assert!(closing.abandon_output());
		assert!(poll_once(waiting.as_mut()).is_some());
		gate.open();
		let _: TaskOutcome = closed(closing).unwrap();
	});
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

#[test]
fn partial_line_is_recorded_while_output_is_kept() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.output(
			at(2),
			id,
			partial_chunk(Stream::Stdout, "half"),
			reserved(&journal, 4),
		);
		let _: TaskOutcome =
			closed(log_thread.close(at(3), Duration::from_millis(3), false, false)).unwrap();
	});
	assert!(event_list(&run_dir).unwrap().contains(&Event::TaskPartial {
		line: ChildLine::new("half"),
		stream: Stream::Stdout,
	}));
}

#[test]
fn abandoned_output_drops_its_partial_line() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let gate = Gate::default();
	let mut stdio = stdio(Box::new(gate.clone()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.info(at(1), None, vec![resource::label(label!("held"))]);
		gate.wait_entered();
		journal.output(
			at(2),
			id,
			partial_chunk(Stream::Stdout, "half"),
			reserved(&journal, 4),
		);
		let closing = log_thread.close(at(3), Duration::from_millis(3), false, false);
		assert!(closing.abandon_output());
		gate.open();
		let _: TaskOutcome = closed(closing).unwrap();
	});
	let partial = Event::TaskPartial {
		line: ChildLine::new("half"),
		stream: Stream::Stdout,
	};
	assert!(
		event_list(&run_dir)
			.unwrap()
			.iter()
			.all(|event| discriminant(event) != discriminant(&partial))
	);
}

#[test]
fn abandoned_close_releases_permits() {
	held_budget(|journal, log_thread, gate| {
		let mut waiting = pin!(waiting_for_a_full_budget(journal, TaskId(0)));
		assert!(poll_once(waiting.as_mut()).is_none());
		let closing = log_thread.close(at(3), Duration::from_millis(3), false, true);
		assert!(poll_once(waiting.as_mut()).is_some());
		gate.open();
		let _: TaskOutcome = closed(closing).unwrap();
	});
}

#[test]
fn broken_log_releases_permits() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open_with(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		&recording_event_opener(1, SharedBuffer::default()),
	)
	.unwrap();
	let cancel = CancellationToken::new();
	thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), BUDGET_LIMIT);
		let _: TaskId = journal.start(at(1), task_start(label!("build"))).unwrap();
		wait_cancelled(&cancel);
		journal.output(
			at(2),
			TaskId(0),
			child_chunk(Stream::Stdout, &["0123456789"]),
			reserved(&journal, BUDGET_LIMIT),
		);
		drop(block_on(journal.reserve(BUDGET_LIMIT)));
		drop(closed(log_thread.close(at(3), Duration::from_millis(3), false, false)).unwrap_err());
	});
}

#[test]
fn permit_is_held_until_its_batch_is_flushed() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let console = Gate::default();
	let event_gate = Gate::holding(b"\"seq\":3,");
	let held = event_gate.clone();
	let mut stdio = stdio(Box::new(console.clone()));
	let log = EventLog::open_with(&mut stdio, &root, header(), PLAIN, at(0), &move |_| {
		Ok(Box::new(held.clone()))
	})
	.unwrap();
	thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, CancellationToken::new(), BUDGET_LIMIT);
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.info(at(1), None, vec![resource::label(label!("held"))]);
		console.wait_entered();
		let mut waiting = pin!(waiting_for_a_full_budget(&journal, id));
		console.open();
		event_gate.wait_entered();
		assert!(poll_once(waiting.as_mut()).is_none());
		event_gate.open();
		drop(block_on(waiting));
		let _: TaskOutcome =
			closed(log_thread.close(at(3), Duration::from_millis(3), false, false)).unwrap();
	});
}

#[test]
fn broken_log_answers_ask_with_io() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio =
		stdio(Box::new(io::sink())).with_prompter(Box::new(ScriptedPrompter::new(vec![
			ScriptedAnswer::Confirm(true),
		])));
	let log = EventLog::open_with(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		&recording_event_opener(1, SharedBuffer::default()),
	)
	.unwrap();
	let cancel = CancellationToken::new();
	let answer = thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		journal.info(at(1), None, vec![resource::label(label!("held"))]);
		wait_cancelled(&cancel);
		let question = vec![resource::label(label!("clean"))];
		let answer = block_on(journal.confirm(at(2), question));
		let _closed = closed(log_thread.close(at(3), Duration::from_millis(3), false, false));
		answer
	});
	assert!(
		matches!(&answer, Err(AskError::Io(error)) if error.kind() == io::ErrorKind::BrokenPipe),
		"{answer:?}"
	);
}

#[test]
fn failed_answer_record_is_kept_by_the_latch() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio =
		stdio(Box::new(io::sink())).with_prompter(Box::new(ScriptedPrompter::new(vec![
			ScriptedAnswer::Confirm(true),
		])));
	let log = EventLog::open_with(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		&recording_event_opener(1, SharedBuffer::default()),
	)
	.unwrap();
	let cancel = CancellationToken::new();
	let (answer, closed) = thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		let oversized = ui::Label::parse(&"x".repeat(OVERSIZED_LINE_LEN)).unwrap();
		let question = vec![resource::label(oversized)];
		let answer = block_on(journal.confirm(at(1), question));
		let closed = closed(log_thread.close(at(2), Duration::from_millis(2), false, false));
		(answer, closed)
	});
	assert!(
		matches!(&answer, Err(AskError::Io(error)) if error.kind() == io::ErrorKind::BrokenPipe),
		"{answer:?}"
	);
	assert!(cancel.is_cancelled());
	assert_eq!(
		closed.unwrap_err().to_string(),
		"cannot append to the event log: no storage space"
	);
}

#[test]
fn hand_over_resolves_after_earlier_entry_and_renders_later_one() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let out = SharedBuffer::default();
	let mut stdio = stdio(Box::new(out.clone()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let (handed_text, released) = thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		journal.info(at(1), None, vec![resource::label(label!("before"))]);
		let lease = block_on(journal.hand_over(at(2)));
		let handed_text = out.text().unwrap();
		journal.info(at(3), None, vec![resource::label(label!("after"))]);
		drop(lease);
		let released = closed(log_thread.close(at(4), Duration::from_millis(4), false, false));
		(handed_text, released)
	});
	assert!(handed_text.contains("before"), "{handed_text}");
	assert!(!handed_text.contains("after"), "{handed_text}");
	assert_eq!(released.unwrap(), TaskOutcome::Passed);
	assert!(out.text().unwrap().contains("after"));
}

#[test]
fn broken_log_hands_over_at_once() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open_with(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		at(0),
		&recording_event_opener(1, SharedBuffer::default()),
	)
	.unwrap();
	let cancel = CancellationToken::new();
	thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		journal.info(at(1), None, vec![resource::label(label!("held"))]);
		wait_cancelled(&cancel);
		let lease = block_on(journal.hand_over(at(2)));
		journal.info(at(3), None, vec![resource::label(label!("after"))]);
		let _closed = closed(log_thread.close(at(4), Duration::from_millis(4), false, false));
		drop(lease);
	});
}
