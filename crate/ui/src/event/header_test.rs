use jiff::Timestamp;

use super::{Event, Record, RunHeader, RunScope, SCHEMA, SUPPORTED_SCHEMA_LIST, decode, encode};
use crate::label;

const SHAPE: &str = r#"{"at":"1970-01-01T00:00:00Z","event":{"run_started":{"argv":[],"cwd":"/","pid":1,"process":"doctor","schema":3,"size":null,"version":"0"}},"seq":0,"task":null}"#;

const SCHEMA_TWO_SHAPE: &str = r#"{"seq":0,"at":"1970-01-01T00:00:00Z","task":null,"event":{"run_started":{"schema":2,"process":"doctor","argv":[],"cwd":"/","pid":1,"version":"0","size":null,"worktree":{"path":"/home/demo/dev/demo-1","branch":"demo-1"}}}}"#;

fn header(scope: Option<RunScope>) -> RunHeader {
	RunHeader {
		argv: Vec::new(),
		cwd: "/".to_owned(),
		pid: 1,
		process: label!("doctor"),
		#[cfg(feature = "report")]
		report_mode: false,
		schema: SCHEMA,
		scope,
		size: None,
		version: "0".to_owned(),
	}
}

fn started(header: RunHeader) -> Record {
	Record {
		at: Timestamp::UNIX_EPOCH,
		event: Event::RunStarted(header),
		seq: 0,
		task: None,
	}
}

#[test]
fn header_without_scope_omits_it() {
	assert_eq!(encode(&started(header(None))), SHAPE);
	assert_eq!(decode(SHAPE).unwrap(), started(header(None)));
}

#[test]
fn run_scope_roundtrips() {
	let record = started(header(Some(RunScope {
		label: "demo-1".to_owned(),
		path: "/home/demo/dev/demo-1".to_owned(),
	})));
	let line = encode(&record);
	assert!(
		line.contains(
			r#""schema":3,"scope":{"label":"demo-1","path":"/home/demo/dev/demo-1"},"size":null"#
		),
		"{line}"
	);
	assert_eq!(decode(&line).unwrap(), record);
}

#[test]
fn schema_is_three() {
	assert_eq!(SCHEMA, 3);
	assert_eq!(SUPPORTED_SCHEMA_LIST, [3]);
}

#[test]
fn schema_two_header_is_refused() {
	let error = decode(SCHEMA_TWO_SHAPE).unwrap_err();
	assert!(
		error
			.to_string()
			.contains("unsupported schema 2, this version reads schema 3"),
		"{error}"
	);
}

#[test]
fn newer_schema_header_decodes() {
	let line = SHAPE.replace(r#""schema":3"#, r#""schema":4"#);
	assert_eq!(
		decode(&line).unwrap(),
		started(RunHeader {
			schema: 4,
			..header(None)
		})
	);
}

#[test]
fn header_with_a_text_schema_is_refused() {
	let line = SHAPE.replace(r#""schema":3"#, r#""schema":"3""#);
	drop(decode(&line).unwrap_err());
}
