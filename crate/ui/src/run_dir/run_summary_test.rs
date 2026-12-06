use std::fs;
use std::iter;

use super::run_summary::{SUMMARY_BYTE_LIMIT, last_summary, run_outcome, summary_of};
use crate::event::{Record, TaskOutcome};
use crate::test_support::counting_reader::CountingReader;
use crate::test_support::event_text::event_text;
use crate::test_support::script;

const LONG_RUN_LINE_COUNT: usize = 10_000;
const WIDE_WARN_BYTE: usize = 600;

fn byte_limit() -> usize {
	usize::try_from(SUMMARY_BYTE_LIMIT).unwrap()
}

fn log_byte_list(record_list: &[Record]) -> Vec<u8> {
	event_text(record_list).into_bytes()
}

fn finished_run() -> Vec<Record> {
	let mut record_list = vec![script::run_started(None), script::started(0, "build")];
	record_list.extend(script::output_list(0, 1, 0, LONG_RUN_LINE_COUNT));
	record_list.push(script::finished(0, TaskOutcome::Passed, 5));
	record_list.push(script::summary(TaskOutcome::Failed, 1, 2, 1250));
	record_list
}

#[test]
fn run_list_reads_outcome_from_the_end() {
	let mut reader = CountingReader::new(log_byte_list(&finished_run()));
	assert_eq!(summary_of(&mut reader), Some((TaskOutcome::Failed, 1250)));
	assert!(
		reader.read_byte_count() < 8 * 1024,
		"{}",
		reader.read_byte_count()
	);
}

#[test]
fn summary_before_appended_records_is_read() {
	let mut record_list = finished_run();
	record_list.push(script::info());
	record_list.push(script::warn("not notified"));
	assert_eq!(
		summary_of(&mut CountingReader::new(log_byte_list(&record_list))),
		Some((TaskOutcome::Failed, 1250))
	);
}

#[test]
fn summary_followed_by_twenty_records_is_read() {
	let mut record_list = finished_run();
	let wide = "w".repeat(WIDE_WARN_BYTE);
	record_list.extend(iter::repeat_with(|| script::warn(&wide)).take(20));
	assert_eq!(
		summary_of(&mut CountingReader::new(log_byte_list(&record_list))),
		Some((TaskOutcome::Failed, 1250))
	);
}

#[test]
fn summary_of_a_run_in_progress_is_none() {
	let mut record_list = finished_run();
	let _summary = record_list.pop();
	assert_eq!(
		summary_of(&mut CountingReader::new(log_byte_list(&record_list))),
		None
	);
}

#[test]
fn summary_of_a_cut_or_garbled_end_is_none() {
	let mut byte_list = log_byte_list(&finished_run());
	byte_list.truncate(byte_list.len() - 10);
	assert_eq!(
		summary_of(&mut CountingReader::new(byte_list.clone())),
		None
	);
	byte_list.extend(b"\n{\n");
	assert_eq!(summary_of(&mut CountingReader::new(byte_list)), None);
	assert_eq!(summary_of(&mut CountingReader::new(Vec::new())), None);
}

#[test]
fn last_line_longer_than_the_byte_limit_reads_at_most_the_limit() {
	let mut byte_list = log_byte_list(&finished_run());
	let oversized = format!("{{\"pad\":\"{}\"}}\n", "x".repeat(byte_limit() * 2));
	byte_list.extend(oversized.into_bytes());
	let mut reader = CountingReader::new(byte_list);
	assert_eq!(summary_of(&mut reader), None);
	assert!(
		reader.read_byte_count() <= byte_limit(),
		"{}",
		reader.read_byte_count()
	);
}

#[test]
fn last_summary_of_a_missing_or_unreadable_log_is_none() {
	let tmp = tempfile::tempdir().unwrap();
	assert_eq!(last_summary(tmp.path()), None);
	fs::create_dir_all(tmp.path().join("events.jsonl")).unwrap();
	assert_eq!(last_summary(tmp.path()), None);
}

#[test]
fn run_outcome_is_the_last_summary_outcome() {
	let tmp = tempfile::tempdir().unwrap();
	assert_eq!(run_outcome(tmp.path()), None);
	fs::write(
		tmp.path().join("events.jsonl"),
		log_byte_list(&finished_run()),
	)
	.unwrap();
	assert_eq!(run_outcome(tmp.path()), Some(TaskOutcome::Failed));
}

#[test]
fn last_summary_reads_the_file() {
	let tmp = tempfile::tempdir().unwrap();
	fs::write(
		tmp.path().join("events.jsonl"),
		log_byte_list(&finished_run()),
	)
	.unwrap();
	assert_eq!(last_summary(tmp.path()), Some((TaskOutcome::Failed, 1250)));
}
