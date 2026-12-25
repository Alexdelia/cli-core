use std::pin::pin;

use ui::{ChildLine, Event, Record, Stream, TaskOutcome, label};

use crate::test_support::paused_session::{paused_session, paused_session_held_within};
use crate::test_support::poll_once::poll_once;
use crate::test_support::scripted_runner::ScriptedRunner;

const LINE_LEN: usize = 1024;
const LINE_COUNT: usize = 256;
const BUDGET_LIMIT: usize = 100 * 1024;

fn line_list(record_list: &[Record]) -> Vec<ChildLine> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskOutput {
				line,
				stream: _stream,
			} = record.event.clone()
			{
				Some(line)
			} else {
				None
			}
		})
		.collect()
}

#[test]
fn paced_output_waits_for_the_budget_and_loses_no_line() {
	let runner = ScriptedRunner::default();
	let line = "x".repeat(LINE_LEN);
	let text = format!("{line}\n").repeat(LINE_COUNT);
	let held = paused_session_held_within(&runner, Vec::new(), BUDGET_LIMIT, async |session| {
		let task = session.task(label!("check"), None).unwrap();
		let waited = {
			let mut paced = pin!(task.output_paced(Stream::Stdout, &text));
			let waited = poll_once(paced.as_mut()).is_none();
			paced.await;
			waited
		};
		let _finished = task.finish(TaskOutcome::Passed);
		waited
	});
	assert!(held.run.end.value);
	assert_eq!(
		line_list(&held.run.record_list),
		vec![ChildLine::new(line); LINE_COUNT]
	);
}

#[test]
fn paced_output_records_every_line() {
	let runner = ScriptedRunner::default();
	let expected = ["one", "", "two"].map(ChildLine::new);
	for (text, line_count) in [("one\n\ntwo\n", 3), ("one\n\ntwo", 3), ("", 0)] {
		let run = paused_session(&runner, async |session| {
			let task = session.task(label!("check"), None).unwrap();
			task.output_paced(Stream::Stderr, text).await;
			let _finished = task.finish(TaskOutcome::Passed);
		});
		assert_eq!(line_list(&run.record_list), expected[..line_count]);
	}
}
