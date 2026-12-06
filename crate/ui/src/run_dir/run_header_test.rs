use std::fs;

use super::run_header::run_header;
use crate::test_support::event_text::event_text;
use crate::test_support::script;

#[test]
fn run_header_is_the_first_record_when_it_starts_the_run() {
	let tmp = tempfile::tempdir().unwrap();
	let event_file = tmp.path().join("events.jsonl");
	fs::write(
		&event_file,
		event_text(&[script::run_started(None), script::info()]),
	)
	.unwrap();
	assert!(run_header(tmp.path()).is_some());
	fs::write(
		&event_file,
		event_text(&[script::info(), script::run_started(None)]),
	)
	.unwrap();
	assert_eq!(run_header(tmp.path()), None);
}
