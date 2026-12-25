use ui::{ChildLine, Event, Record, Stream, TaskId, TaskOutcome, label};

use crate::test_support::event_kind::is_task_partial;
use crate::test_support::paused_session::paused_session;
use crate::test_support::scripted_runner::ScriptedRunner;

fn output_list(record_list: &[Record]) -> Vec<(Option<TaskId>, Stream, ChildLine)> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskOutput { stream, line } = record.event.clone() {
				Some((record.task, stream, line))
			} else {
				None
			}
		})
		.collect()
}

fn recorded(stream: Stream, text: &str) -> Vec<Record> {
	let runner = ScriptedRunner::default();
	paused_session(&runner, async |session| {
		let task = session.task(label!("check"), None).unwrap();
		task.output(stream, text);
		let _finished = task.finish(TaskOutcome::Passed);
	})
	.record_list
}

#[test]
fn every_line_is_recorded_as_task_output() {
	for text in ["one\n\ntwo\n", "one\n\ntwo"] {
		let record_list = recorded(Stream::Stderr, text);
		assert_eq!(
			output_list(&record_list),
			["one", "", "two"].map(|line| (Some(TaskId(0)), Stream::Stderr, ChildLine::new(line)))
		);
		assert!(
			!record_list
				.iter()
				.any(|record| is_task_partial(&record.event))
		);
	}
}

#[test]
fn empty_text_records_nothing() {
	assert_eq!(
		output_list(&recorded(Stream::Stdout, "")),
		Vec::<(Option<TaskId>, Stream, ChildLine)>::new()
	);
}
