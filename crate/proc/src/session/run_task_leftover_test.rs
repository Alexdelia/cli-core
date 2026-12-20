use crate::runner::Signal;
use crate::test_support::argv_program::program;
use crate::test_support::debug_record::debug_message_list;
use crate::test_support::event_kind::{is_task_finished, is_task_output};
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::paused_session;
use crate::test_support::run_task_script::{at_list, finished_event};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use jiff::Timestamp;
use tokio::time::advance;
use ui::test_support::run_input::at;
use ui::{ChildExit, ChildLine, Event, Record, Stream, TaskOutcome, label};

const KILL_AFTER_GRACE: &str = "killing the process group cause=\"grace expired\"";

const STOPPED: &str = "stopped reading output held after exit";

fn finished_at(record_list: &[Record]) -> Vec<Timestamp> {
	at_list(record_list, is_task_finished)
}

#[test]
fn leftover_output_is_terminated_then_killed_after_grace() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.chunk(millisecond(10_000), Stream::Stdout, &["late"]);
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("serve"), None, program(&["serve"]))
			.await
			.unwrap()
	});
	assert_eq!(
		script.signal_list(),
		[
			(millisecond(100), Signal::Terminate),
			(millisecond(5100), Signal::Kill)
		]
	);
	assert_eq!(
		finished_event(&run.record_list),
		Event::TaskFinished {
			outcome: TaskOutcome::Passed,
			duration_ms: 100,
			exit: Some(ChildExit::Code(0)),
		}
	);
	assert_eq!(finished_at(&run.record_list), [at(5200)]);
	assert_eq!(at_list(&run.record_list, is_task_output), [at(0)]);
	assert_eq!(
		at_list(&run.record_list, |event| *event == Event::Tick),
		[at(50), at(1000), at(2000), at(3000), at(4000), at(5000)]
	);
	assert_eq!(
		debug_message_list(&run.record_list),
		[KILL_AFTER_GRACE, STOPPED]
	);
}

#[test]
fn held_output_stops_reading_100ms_after_kill() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.holding_output_open();
	let runner = ScriptedRunner::default().child(&["adb"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("adb"), None, program(&["adb"]))
			.await
			.unwrap()
	});
	assert_eq!(
		script.signal_list(),
		[
			(millisecond(100), Signal::Terminate),
			(millisecond(5100), Signal::Kill)
		]
	);
	assert_eq!(finished_at(&run.record_list), [at(5200)]);
	assert_eq!(
		debug_message_list(&run.record_list),
		[KILL_AFTER_GRACE, STOPPED]
	);
}

#[test]
fn output_flood_after_exit_does_not_starve_the_grace() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.flooding_until(millisecond(5600));
	let runner = ScriptedRunner::default().child(&["yes"], script.clone());
	let run = paused_session(&runner, async |session| {
		let advancer = tokio::spawn(async {
			loop {
				advance(millisecond(100)).await;
			}
		});
		let finished = session
			.run(label!("yes"), None, program(&["yes"]))
			.await
			.unwrap();
		advancer.abort();
		finished
	});
	assert_eq!(
		script.signal_list(),
		[
			(millisecond(100), Signal::Terminate),
			(millisecond(5100), Signal::Kill)
		]
	);
	assert_eq!(
		debug_message_list(&run.record_list),
		[KILL_AFTER_GRACE, STOPPED]
	);
}

#[test]
fn terminate_to_a_gone_group_arms_no_kill() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.holding_output_open()
		.with_group_gone();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("serve"), None, program(&["serve"]))
			.await
			.unwrap()
	});
	assert_eq!(
		script.signal_list(),
		[(millisecond(100), Signal::Terminate)]
	);
	assert_eq!(finished_at(&run.record_list), [at(5200)]);
	assert_eq!(
		debug_message_list(&run.record_list),
		[
			"cannot send Terminate to the process group: No such process (os error 3)",
			STOPPED
		]
	);
}

#[test]
fn output_closing_within_grace_is_kept_and_not_killed() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(1)))
		.chunk(millisecond(300), Stream::Stderr, &["late"]);
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("serve"), None, program(&["serve"]))
			.await
			.unwrap()
	});
	assert_eq!(
		script.signal_list(),
		[(millisecond(100), Signal::Terminate)]
	);
	assert_eq!(run.end.value.outcome, TaskOutcome::Failed);
	let late = Event::TaskOutput {
		stream: Stream::Stderr,
		line: ChildLine::new("late"),
	};
	assert_eq!(at_list(&run.record_list, |event| *event == late), [at(300)]);
	assert_eq!(at_list(&run.record_list, is_task_finished), [at(300)]);
}
