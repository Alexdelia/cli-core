use std::io;
use std::pin::pin;
use std::thread;
use std::time::Duration;

use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::private_root::private_root;
use ui::test_support::run_input::at;
use ui::{EventLog, Stream, TaskOutcome};

use super::log_thread::log_thread;
use super::message::{MESSAGE_SLOT, Message};
use crate::test_support::child_chunk::child_chunk;
use crate::test_support::closed::closed;
use crate::test_support::poll_once::poll_once;
use crate::test_support::run_input::{PLAIN, header, stdio};

#[test]
fn message_slot_holds_no_inline_task_start() {
	assert!(size_of::<Message>() <= 112, "{}", size_of::<Message>());
}

#[test]
fn chunk_reservation_counts_the_message_slot() {
	let chunk = child_chunk(Stream::Stdout, &["abc"]);
	let limit = chunk.byte_len() + MESSAGE_SLOT;
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, CancellationToken::new(), limit);
		let first = poll_once(pin!(journal.reserve_chunk(&chunk))).unwrap();
		let mut second = pin!(journal.reserve_chunk(&chunk));
		assert!(poll_once(second.as_mut()).is_none());
		drop(first);
		assert!(poll_once(second.as_mut()).is_some());
		let _: TaskOutcome =
			closed(log_thread.close(at(1), Duration::from_millis(1), false, false)).unwrap();
	});
}
