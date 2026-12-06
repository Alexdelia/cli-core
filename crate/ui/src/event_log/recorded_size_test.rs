use std::fs;

use super::recorded_size::recorded_size;
use crate::event::{TerminalSize, encode};
use crate::test_support::script;

fn size_of(first_line: &str) -> Option<TerminalSize> {
	let tmp = tempfile::tempdir().unwrap();
	fs::write(
		tmp.path().join("events.jsonl"),
		format!("{first_line}\n{{\n"),
	)
	.unwrap();
	recorded_size(tmp.path())
}

#[test]
fn recorded_size_reads_the_header() {
	assert_eq!(
		size_of(&encode(&script::run_started(Some((5, 70))))),
		Some(TerminalSize { cols: 70, rows: 5 })
	);
	assert_eq!(size_of(&encode(&script::run_started(None))), None);
}

#[test]
fn recorded_size_without_header_is_unknown() {
	assert_eq!(size_of(&encode(&script::info())), None);
	assert_eq!(size_of("{"), None);
	let tmp = tempfile::tempdir().unwrap();
	assert_eq!(recorded_size(tmp.path()), None);
}
