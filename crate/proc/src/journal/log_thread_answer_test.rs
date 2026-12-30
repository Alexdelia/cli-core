use super::{QUEUE_BYTE_LIMIT, log_thread};
use crate::test_support::block_on::block_on;
use crate::test_support::closed::closed;
use crate::test_support::journal_feed::OVERSIZED_LINE_LEN;
use crate::test_support::run_input::{PLAIN, header, stdio};
use std::io;
use std::thread;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::failing_writer::recording_event_opener;
use ui::test_support::private_root::private_root;
use ui::test_support::run_input::at;
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{EventLog, TaskOutcome, label, resource};

#[test]
fn answer_is_given_without_a_log() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio =
		stdio(Box::new(io::sink())).with_prompter(Box::new(ScriptedPrompter::new(vec![
			ScriptedAnswer::Confirm(true),
			ScriptedAnswer::Confirm(false),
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
	let (first, second) = thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		let oversized = ui::Label::parse(&"x".repeat(OVERSIZED_LINE_LEN)).unwrap();
		let first = block_on(journal.confirm(at(1), vec![resource::label(oversized)]));
		let question = vec![resource::label(label!("clean"))];
		let second = block_on(journal.confirm(at(2), question));
		let closed = closed(log_thread.close(at(3), Duration::from_millis(3), false, false));
		assert_eq!(closed.unwrap(), TaskOutcome::Passed);
		(first, second)
	});
	assert!(first.unwrap());
	assert!(!second.unwrap());
	assert!(!cancel.is_cancelled());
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
