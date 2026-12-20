use super::{Replay, ReplayError};
use crate::redaction::Redaction;
use crate::runner::Runner;
use crate::test_support::event_file::{event_file, write_event_file};
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::paused_session;
use crate::test_support::replay_record::program;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::task_record::{run_started, task_finished, task_started};
use std::path::Path;
use ui::{ChildExit, Record, SCHEMA, Stream, label};

fn replay_error(text: &str) -> ReplayError {
	let tmp = tempfile::tempdir().unwrap();
	Replay::from_event_file(
		&write_event_file(tmp.path(), text),
		Redaction::new(None, None),
	)
	.err()
	.unwrap()
}

fn build_record_list(runner: &dyn Runner) -> Vec<Record> {
	paused_session(runner, async |session| {
		session
			.run(label!("build"), None, program(&["build", "--all"]))
			.await
			.unwrap()
	})
	.record_list
}

#[test]
fn replay_reproduces_each_live_record() {
	let live_child = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a", "b"])
		.partial(millisecond(0), Stream::Stdout, "1/8")
		.partial(millisecond(0), Stream::Stdout, "2/8")
		.chunk(millisecond(100), Stream::Stderr, &["c"])
		.partial(millisecond(300), Stream::Stderr, "3/8")
		.chunk(millisecond(400), Stream::Stdout, &["d"])
		.exit(millisecond(500), Some(ChildExit::Code(3)));
	let live = build_record_list(&ScriptedRunner::default().child(&["build", "--all"], live_child));
	let tmp = tempfile::tempdir().unwrap();
	let replay =
		Replay::from_event_file(&event_file(tmp.path(), &live), Redaction::new(None, None))
			.unwrap();
	assert_eq!(build_record_list(&replay), live);
}

#[test]
fn replay_answers_from_a_log_recorded_by_session() {
	let live_child = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a", "b"])
		.chunk(millisecond(100), Stream::Stderr, &["c"])
		.exit(millisecond(200), Some(ChildExit::Code(3)));
	let live = paused_session(
		&ScriptedRunner::default().child(&["build", "--all"], live_child),
		async |session| {
			session
				.run(label!("build"), None, program(&["build", "--all"]))
				.await
				.unwrap()
		},
	);
	let tmp = tempfile::tempdir().unwrap();
	let event_file = write_event_file(tmp.path(), &live.event_text);
	let replay = Replay::from_event_file(&event_file, Redaction::new(None, None)).unwrap();
	assert_eq!(replay.unconsumed(), [vec!["build", "--all"]]);
	let replayed = paused_session(&replay, async |session| {
		session
			.run(label!("build"), None, program(&["build", "--all"]))
			.await
			.unwrap()
	});
	assert_eq!(replayed.end.value, live.end.value);
	assert_eq!(replayed.record_list, live.record_list);
	assert_eq!(replay.unconsumed(), Vec::<Vec<String>>::new());
}

#[test]
fn replay_other_schema_is_error() {
	let future_header = ui::encode(&run_started(SCHEMA))
		.replace(&format!("\"schema\":{SCHEMA}"), "\"schema\":99")
		.replace("\"argv\"", "\"command_line\"");
	let error = replay_error(&format!(
		"{future_header}\n{{\"seq\":1,\"event\":{{\"unknown\":{{}}}}}}\n"
	));
	assert_eq!(format!("{error:?}"), "Schema { found: 99, expected: 3 }");
}

#[test]
fn replay_of_an_unreadable_event_file_is_error() {
	let error = Replay::from_event_file(
		Path::new("/nonexistent/events.jsonl"),
		Redaction::new(None, None),
	)
	.err()
	.unwrap();
	assert!(
		matches!(&error, ReplayError::Read(source) if source.raw_os_error() == Some(2_i32)),
		"{error:?}"
	);
}

#[test]
fn replay_invalid_record_is_error_naming_line() {
	let header = ui::encode(&run_started(SCHEMA));
	let error = replay_error(&format!("{header}\n{{\n"));
	assert_eq!(format!("{error:?}"), "Decode { line: 2 }");
}

#[test]
fn replay_skips_a_truncated_last_line() {
	let complete = [
		run_started(SCHEMA),
		task_started(0, 0, &["build"], "/"),
		task_finished(0, 0, 0, Some(ChildExit::Code(0))),
	]
	.map(|record| format!("{}\n", ui::encode(&record)))
	.concat();
	let cut = ui::encode(&task_started(1, 0, &["late"], "/"));
	let tmp = tempfile::tempdir().unwrap();
	let half = cut.len().div_euclid(2);
	let event_file = write_event_file(
		tmp.path(),
		&format!("{complete}{}", cut.get(..half).unwrap()),
	);
	let replay = Replay::from_event_file(&event_file, Redaction::new(None, None)).unwrap();
	assert_eq!(replay.unconsumed(), [vec!["build"]]);
}

#[test]
fn replay_without_header_is_error() {
	let task = ui::encode(&task_started(0, 0, &["build"], "/"));
	for text in [format!("{task}\n"), String::new(), "{\n".to_owned()] {
		assert_eq!(format!("{:?}", replay_error(&text)), "Decode { line: 1 }");
	}
}
