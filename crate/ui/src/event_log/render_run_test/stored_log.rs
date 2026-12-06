use std::fs;

use super::event_file::write_event_file;
use crate::event::{SCHEMA, encode};
use crate::event_log::{render_report, render_run};
use crate::test_support::captured::captured;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::script;

fn header_of_schema(schema: u32) -> String {
	encode(&script::run_started(None)).replace(
		&format!("\"schema\":{SCHEMA}"),
		&format!("\"schema\":{schema}"),
	)
}

#[test]
fn render_run_other_schema_is_error() {
	let tmp = tempfile::tempdir().unwrap();
	let future_record = header_of_schema(99).replace("\"pid\"", "\"new_field\":true,\"pid\"");
	write_event_file(
		tmp.path(),
		&[
			future_record,
			"{\"seq\":1,\"event\":{\"unknown\":{}}}".to_owned(),
		],
	);
	let mut replay = captured(None);
	let error = render_run(tmp.path(), &mut replay.stdio, TTY, false, &|| false).unwrap_err();
	assert_eq!(
		error.to_string(),
		format!(
			"run {} has schema 99, this version reads schema 3",
			tmp.path().display()
		)
	);
	assert_eq!(replay.out.text().unwrap(), "");
}

#[test]
fn schema_two_run_is_refused_on_replay() {
	let tmp = tempfile::tempdir().unwrap();
	write_event_file(tmp.path(), &[header_of_schema(2), encode(&script::info())]);
	let refused = format!(
		"run {} has schema 2, this version reads schema 3",
		tmp.path().display()
	);
	let mut replay = captured(None);
	let run_error = render_run(tmp.path(), &mut replay.stdio, PLAIN, false, &|| false).unwrap_err();
	assert_eq!(run_error.to_string(), refused);
	let report_error =
		render_report(tmp.path(), &mut replay.stdio, PLAIN, false, &|| false).unwrap_err();
	assert_eq!(report_error.to_string(), refused);
	assert_eq!(replay.out.text().unwrap(), "");
	assert_eq!(replay.err.text().unwrap(), "");
}

#[test]
fn render_run_missing_log_is_read_error() {
	let tmp = tempfile::tempdir().unwrap();
	let mut replay = captured(None);
	let error = render_run(tmp.path(), &mut replay.stdio, TTY, false, &|| false).unwrap_err();
	assert_eq!(
		error.to_string(),
		format!(
			"cannot read the event log {}/events.jsonl: No such file or directory (os error 2)",
			tmp.path().display()
		)
	);
}

#[test]
fn render_run_without_header_is_decode_error() {
	let tmp = tempfile::tempdir().unwrap();
	let mut replay = captured(None);
	write_event_file(tmp.path(), &[encode(&script::info())]);
	let first_line = format!(
		"invalid record at line 1 of {}/events.jsonl",
		tmp.path().display()
	);
	let headless = render_run(tmp.path(), &mut replay.stdio, TTY, false, &|| false).unwrap_err();
	assert_eq!(headless.to_string(), first_line);
	fs::write(tmp.path().join("events.jsonl"), "").unwrap();
	let empty = render_run(tmp.path(), &mut replay.stdio, TTY, false, &|| false).unwrap_err();
	assert_eq!(empty.to_string(), first_line);
}

#[test]
fn render_run_corrupt_line_is_decode_error() {
	let tmp = tempfile::tempdir().unwrap();
	write_event_file(
		tmp.path(),
		&[
			encode(&script::run_started(None)),
			encode(&script::info()),
			"{".to_owned(),
		],
	);
	let mut replay = captured(None);
	let error = render_run(tmp.path(), &mut replay.stdio, PLAIN, false, &|| false).unwrap_err();
	assert_eq!(
		error.to_string(),
		format!(
			"invalid record at line 3 of {}/events.jsonl",
			tmp.path().display()
		)
	);
	assert_eq!(replay.out.text().unwrap(), "info: docker\n");
}

#[test]
fn render_run_ignores_an_unterminated_last_line() {
	let tmp = tempfile::tempdir().unwrap();
	let complete = [encode(&script::run_started(None)), encode(&script::info())];
	let cut = encode(&script::info());
	let half = cut.get(..cut.len().checked_div(2).unwrap()).unwrap();
	let text = format!("{}\n{half}", complete.join("\n"));
	fs::write(tmp.path().join("events.jsonl"), text).unwrap();
	let mut replay = captured(None);
	render_run(tmp.path(), &mut replay.stdio, PLAIN, false, &|| false).unwrap();
	assert_eq!(replay.out.text().unwrap(), "info: docker\n");
}

#[test]
fn render_run_of_an_unterminated_header_is_decode_error() {
	let tmp = tempfile::tempdir().unwrap();
	fs::write(
		tmp.path().join("events.jsonl"),
		encode(&script::run_started(None)),
	)
	.unwrap();
	let mut replay = captured(None);
	let error = render_run(tmp.path(), &mut replay.stdio, PLAIN, false, &|| false).unwrap_err();
	assert_eq!(
		error.to_string(),
		format!(
			"invalid record at line 1 of {}/events.jsonl",
			tmp.path().display()
		)
	);
}
