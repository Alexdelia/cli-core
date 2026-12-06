use std::fs;
use std::path::{Path, PathBuf};

use super::event_file::EventFile;
use super::event_file_error::EventFileError;
use crate::event::{Record, SCHEMA, encode};
use crate::test_support::script;

fn event_file(dir: &Path, text: &str) -> PathBuf {
	let path = dir.join("events.jsonl");
	fs::write(&path, text).unwrap();
	path
}

fn record_list(file: &EventFile) -> Vec<Record> {
	file.record_list().map(Result::unwrap).collect()
}

#[test]
fn event_file_yields_every_complete_line_with_the_header() {
	let tmp = tempfile::tempdir().unwrap();
	let header = script::run_started(None);
	let info = script::info();
	let cut = encode(&info);
	let text = format!(
		"{}\n{}\n{}",
		encode(&header),
		encode(&info),
		cut.get(..cut.len().checked_div(2).unwrap()).unwrap()
	);
	let file = EventFile::read(&event_file(tmp.path(), &text)).unwrap();
	assert_eq!(record_list(&file), [header, info]);
}

fn header_of_schema(schema: u32) -> String {
	encode(&script::run_started(None)).replace(
		&format!("\"schema\":{SCHEMA}"),
		&format!("\"schema\":{schema}"),
	)
}

#[test]
fn schema_3_is_accepted() {
	let tmp = tempfile::tempdir().unwrap();
	let header = header_of_schema(3);
	let file = EventFile::read(&event_file(tmp.path(), &format!("{header}\n"))).unwrap();
	assert_eq!(file.record_list().count(), 1);
}

#[test]
fn schema_2_and_4_are_refused() {
	let tmp = tempfile::tempdir().unwrap();
	for schema in [2, 4] {
		let reshaped = header_of_schema(schema).replace("\"argv\"", "\"command_line\"");
		let error = EventFile::read(&event_file(tmp.path(), &format!("{reshaped}\n")))
			.err()
			.unwrap();
		assert_eq!(
			format!("{error:?}"),
			format!("Schema {{ expected: 3, found: {schema} }}")
		);
	}
}

#[test]
fn event_file_names_the_corrupt_line() {
	let tmp = tempfile::tempdir().unwrap();
	let text = format!("{}\n{{\n", encode(&script::run_started(None)));
	let file = EventFile::read(&event_file(tmp.path(), &text)).unwrap();
	let error_list: Vec<String> = file
		.record_list()
		.filter_map(Result::err)
		.map(|error: EventFileError| format!("{error:?}"))
		.collect();
	assert_eq!(error_list, ["Decode { line: 2 }"]);
}

#[test]
fn event_file_of_a_missing_file_is_read_error() {
	let tmp = tempfile::tempdir().unwrap();
	let error = EventFile::read(&tmp.path().join("events.jsonl"))
		.err()
		.unwrap();
	assert!(format!("{error:?}").starts_with("Read("), "{error:?}");
}

#[test]
fn event_file_without_a_header_is_decode_error() {
	let tmp = tempfile::tempdir().unwrap();
	for text in ["", "{\n"] {
		let error = EventFile::read(&event_file(tmp.path(), text))
			.err()
			.unwrap();
		assert_eq!(format!("{error:?}"), "Decode { line: 1 }", "{text:?}");
	}
}
