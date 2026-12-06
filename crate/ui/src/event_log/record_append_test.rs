use std::fs;
use std::io;

use jiff::Timestamp;

use super::record_append::record_appended;
use crate::event::{Event, Record, TaskOutcome, decode};
use crate::test_support::event_text::event_text;
use crate::test_support::script;

fn finished_run() -> Vec<Record> {
	let mut summary = script::summary(TaskOutcome::Passed, 1, 1, 5);
	summary.seq = 7;
	vec![script::run_started(None), summary]
}

#[test]
fn record_appended_follows_the_last_seq_without_a_task() {
	let dir = tempfile::tempdir().unwrap();
	fs::write(dir.path().join("events.jsonl"), event_text(&finished_run())).unwrap();
	let at = Timestamp::UNIX_EPOCH;
	let event = script::info().event;
	record_appended(dir.path(), at, event.clone()).unwrap();
	let text = fs::read_to_string(dir.path().join("events.jsonl")).unwrap();
	let line_list: Vec<&str> = text.lines().collect();
	assert_eq!(line_list.len(), 3, "{text}");
	assert_eq!(
		decode(line_list[2]).unwrap(),
		Record {
			at,
			event,
			seq: 8,
			task: None,
		}
	);
}

#[test]
fn record_appended_to_a_missing_run_fails() {
	let dir = tempfile::tempdir().unwrap();
	let error = record_appended(dir.path(), Timestamp::UNIX_EPOCH, Event::Tick).unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::NotFound);
}

#[test]
fn record_appended_after_a_garbled_end_fails_and_writes_nothing() {
	let dir = tempfile::tempdir().unwrap();
	let event_file = dir.path().join("events.jsonl");
	fs::write(&event_file, "{\n").unwrap();
	let error = record_appended(dir.path(), Timestamp::UNIX_EPOCH, Event::Tick).unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::InvalidData);
	assert_eq!(fs::read_to_string(&event_file).unwrap(), "{\n");
}
