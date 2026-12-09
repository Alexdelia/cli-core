use std::time::Duration;

use ui::{ChildExit, Event, Stream, label};

use crate::program::Program;
use crate::test_support::paused_session::paused_session;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;

fn is_log_pointer(event: &Event) -> bool {
	matches!(event, Event::Info(fragment_list) if format!("{fragment_list:?}").contains("tool.log"))
}

fn tool_printing(line_list: &[&str]) -> ScriptedRunner {
	let script = ScriptedChild::default()
		.chunk(Duration::ZERO, Stream::Stdout, line_list)
		.exit(Duration::ZERO, Some(ChildExit::Code(0)));
	ScriptedRunner::default().child(&["tool"], script)
}

#[test]
fn log_pointer_is_recorded_after_a_tool_that_printed() {
	let runner = tool_printing(&["bad"]);
	let run = paused_session(&runner, async |session| {
		let _finished = session
			.run(label!("tool"), None, Program::new("tool", "/"))
			.await
			.unwrap();
		session.log_pointer(None, &label!("tool"));
	});
	assert_eq!(
		run.record_list
			.iter()
			.filter(|record| is_log_pointer(&record.event))
			.count(),
		1
	);
}

#[test]
fn log_pointer_is_not_recorded_after_a_silent_tool() {
	let runner = tool_printing(&[]);
	let run = paused_session(&runner, async |session| {
		let _finished = session
			.run(label!("tool"), None, Program::new("tool", "/"))
			.await
			.unwrap();
		session.log_pointer(None, &label!("tool"));
	});
	assert!(
		!run.record_list
			.iter()
			.any(|record| is_log_pointer(&record.event))
	);
}
