use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::iter;

use super::event_tail::EventTail;
use crate::event::{Record, encode};
use crate::test_support::script;

fn drained(tail: &mut EventTail) -> Vec<Record> {
	iter::from_fn(|| tail.next_record().unwrap()).collect()
}

#[test]
fn event_tail_keeps_a_partial_line_until_it_is_complete() {
	let tmp = tempfile::tempdir().unwrap();
	let event_file = tmp.path().join("events.jsonl");
	let header = script::run_started(None);
	let info = script::info();
	let line = format!("{}\n", encode(&info));
	let (head, rest) = line.split_at(line.len().checked_div(2).unwrap());
	fs::write(&event_file, format!("{}\n{head}", encode(&header))).unwrap();
	let mut tail = EventTail::open(&event_file).unwrap();
	assert_eq!(drained(&mut tail), [header]);
	OpenOptions::new()
		.append(true)
		.open(&event_file)
		.unwrap()
		.write_all(rest.as_bytes())
		.unwrap();
	assert_eq!(drained(&mut tail), [info]);
	tail.finish().unwrap();
}

#[test]
fn event_tail_of_a_non_utf8_line_is_decode_error() {
	let tmp = tempfile::tempdir().unwrap();
	let event_file = tmp.path().join("events.jsonl");
	let mut text = format!("{}\n", encode(&script::run_started(None))).into_bytes();
	text.extend(b"\xff\n");
	fs::write(&event_file, text).unwrap();
	let mut tail = EventTail::open(&event_file).unwrap();
	assert!(tail.next_record().unwrap().is_some());
	assert_eq!(
		format!("{:?}", tail.next_record().unwrap_err()),
		"Decode { line: 2 }"
	);
}

#[test]
fn event_tail_of_a_directory_is_read_error() {
	let tmp = tempfile::tempdir().unwrap();
	let mut tail = EventTail::open(tmp.path()).unwrap();
	assert!(format!("{:?}", tail.next_record().unwrap_err()).starts_with("Read("));
}

#[test]
fn event_tail_of_an_unsupported_schema_is_schema_error() {
	let tmp = tempfile::tempdir().unwrap();
	let event_file = tmp.path().join("events.jsonl");
	let header = encode(&script::run_started(None)).replace("\"schema\":3", "\"schema\":2");
	fs::write(&event_file, format!("{header}\n")).unwrap();
	let mut tail = EventTail::open(&event_file).unwrap();
	assert_eq!(
		format!("{:?}", tail.next_record().unwrap_err()),
		"Schema { expected: 3, found: 2 }"
	);
}
