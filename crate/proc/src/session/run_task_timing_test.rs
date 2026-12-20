use super::finished::End;
use crate::runner::Signal;
use crate::test_support::argv_program::program;
use crate::test_support::event_kind::{is_summary, is_task_output, is_task_started};
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::paused_session;
use crate::test_support::run_task_script::{at_list, exiting_at, finished_event};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use clock::{Clock as _, SystemClock};
use jiff::Timestamp;
use std::time::Duration;
use ui::test_support::run_input::at;
use ui::{ChildExit, Event, Stream, TaskOutcome, label};

#[test]
fn tick_after_silence() {
	let child = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.chunk(millisecond(200), Stream::Stdout, &["b"])
		.exit(millisecond(200), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["build"], child);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, program(&["build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		at_list(&run.record_list, |event| *event == Event::Tick),
		[at(50)]
	);
	assert_eq!(at_list(&run.record_list, is_task_output), [at(0), at(200)]);
}

#[test]
fn no_tick_without_output() {
	let runner = ScriptedRunner::default().child(&["build"], exiting_at(millisecond(200), 0));
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, program(&["build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		at_list(&run.record_list, |event| *event == Event::Tick),
		Vec::<Timestamp>::new()
	);
}

#[test]
fn duration_spans_spawn_to_exit() {
	let script = exiting_at(millisecond(1250), 0);
	let runner = ScriptedRunner::default().child(&["build"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, program(&["build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		finished_event(&run.record_list),
		Event::TaskFinished {
			outcome: TaskOutcome::Passed,
			duration_ms: 1250,
			exit: Some(ChildExit::Code(0)),
		}
	);
	assert_eq!(run.end.value.outcome, TaskOutcome::Passed);
	assert_eq!(run.end.value.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(script.signal_list(), Vec::<(Duration, Signal)>::new());
}

#[test]
fn task_start_does_not_advance_paused_time() {
	let runner = ScriptedRunner::default()
		.child(&["a"], exiting_at(millisecond(0), 0))
		.child(&["b"], exiting_at(millisecond(0), 0));
	let run = paused_session(&runner, async |session| {
		let timer = SystemClock::at(at(0));
		tokio::join!(timer.sleep(millisecond(5000)), async {
			let _first = session
				.run(label!("a"), None, program(&["a"]))
				.await
				.unwrap();
			let _second = session
				.run(label!("b"), None, program(&["b"]))
				.await
				.unwrap();
		});
	});
	assert_eq!(at_list(&run.record_list, is_task_started), [at(0), at(0)]);
	assert_eq!(at_list(&run.record_list, is_summary), [at(5000)]);
}
