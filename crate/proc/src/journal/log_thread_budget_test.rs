use super::{Journal, QueuePermit, log_thread};
use crate::test_support::block_on::block_on;
use crate::test_support::cancelled::wait_cancelled;
use crate::test_support::child_chunk::child_chunk;
use crate::test_support::closed::closed;
use crate::test_support::gate::Gate;
use crate::test_support::journal_feed::{BUDGET_LIMIT, held_budget};
use crate::test_support::poll_once::poll_once;
use crate::test_support::reserved::reserved;
use crate::test_support::run_input::{PLAIN, header, stdio};
use std::io;
use std::pin::pin;
use std::thread;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use ui::test_support::failing_writer::recording_event_opener;
use ui::test_support::private_root::private_root;
use ui::test_support::run_input::{at, task_start};
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{EventLog, Stream, TaskId, TaskOutcome, label, resource};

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

#[test]
fn immediate_reservation_never_waits_and_still_fills_the_budget() {
	held_budget(|journal, log_thread, gate| {
		for line in ["first", "second"] {
			let chunk = child_chunk(Stream::Stdout, &[line]);
			let permit = journal.reserve_chunk_now(&chunk);
			journal.output(at(2), TaskId(0), chunk, permit);
		}
		let mut waiting = pin!(journal.reserve(1));
		assert!(poll_once(waiting.as_mut()).is_none());
		gate.open();
		drop(block_on(waiting));
		drop(block_on(journal.reserve(BUDGET_LIMIT)));
		let _: TaskOutcome =
			closed(log_thread.close(at(3), Duration::from_millis(3), false, false)).unwrap();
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
