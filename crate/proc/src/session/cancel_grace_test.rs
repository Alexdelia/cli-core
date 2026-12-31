use crate::runner::Signal;
use crate::signal_source::Interrupt;
use crate::test_support::cancel_script::{
	KILL_AFTER_GRACE, STOPPED_AFTER_EXIT, event_list, killed,
};
use crate::test_support::debug_record::debug_message_list;
use crate::test_support::paused_session::paused_session_interrupted;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{finished_list, long_running, program};
use ui::test_support::run_input::at;
use ui::{ChildExit, Event, TaskOutcome, label};

#[test]
fn first_interrupt_forwards_then_kills_after_grace() {
	let script = long_running().ignoring_interrupt();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| session.run(label!("serve"), None, program("serve")).await,
	);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Interrupt), (second(6), Signal::Kill)]
	);
	assert_eq!(
		finished_list(&run.record_list),
		[(at(6000), killed(6000, Signal::Kill))]
	);
	assert_eq!(debug_message_list(&run.record_list), [KILL_AFTER_GRACE]);
}

#[test]
fn child_leaving_within_grace_is_not_killed() {
	let script = long_running();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| session.run(label!("serve"), None, program("serve")).await,
	);
	assert_eq!(script.signal_list(), [(second(1), Signal::Interrupt)]);
	assert_eq!(
		finished_list(&run.record_list),
		[(at(1000), killed(1000, Signal::Interrupt))]
	);
}

#[test]
fn cancelled_child_exiting_zero_is_failed() {
	let script = ScriptedChild::default()
		.exit(second(2), Some(ChildExit::Code(0)))
		.ignoring_interrupt();
	let runner = ScriptedRunner::default().child(&["serve"], script);
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| session.run(label!("serve"), None, program("serve")).await,
	);
	let event_list = event_list(&run.record_list);
	let closing = &event_list[event_list.len().saturating_sub(2)..];
	assert_eq!(
		closing,
		[
			Event::TaskFinished {
				outcome: TaskOutcome::Failed,
				duration_ms: 2000,
				exit: Some(ChildExit::Code(0)),
			},
			Event::Summary {
				cached: None,
				failed: None,
				outcome: TaskOutcome::Failed,
				passed: 0,
				skipped: None,
				total: 1,
				duration_ms: 2000,
				waiting: 0,
			},
		]
	);
	assert_eq!(run.end.value.unwrap().outcome, TaskOutcome::Failed);
}

#[test]
fn held_exit_after_forward_adds_no_terminate() {
	let script = ScriptedChild::default()
		.exit(second(2), Some(ChildExit::Code(0)))
		.ignoring_interrupt()
		.holding_output_open();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| session.run(label!("serve"), None, program("serve")).await,
	);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Interrupt), (second(6), Signal::Kill)]
	);
	assert_eq!(
		finished_list(&run.record_list),
		[(
			at(6100),
			Event::TaskFinished {
				outcome: TaskOutcome::Failed,
				duration_ms: 2000,
				exit: Some(ChildExit::Code(0)),
			}
		)]
	);
	assert_eq!(
		debug_message_list(&run.record_list),
		[KILL_AFTER_GRACE, STOPPED_AFTER_EXIT]
	);
}

#[test]
fn child_never_exiting_stops_reading_after_kill() {
	let script = ScriptedChild::default().holding_output_open();
	let runner = ScriptedRunner::default().child(&["stuck"], script.clone());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| session.run(label!("stuck"), None, program("stuck")).await,
	);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Interrupt), (second(6), Signal::Kill)]
	);
	assert_eq!(
		finished_list(&run.record_list),
		[(
			at(6100),
			Event::TaskFinished {
				outcome: TaskOutcome::Failed,
				duration_ms: 6100,
				exit: None,
			}
		)]
	);
	assert_eq!(
		debug_message_list(&run.record_list),
		[
			KILL_AFTER_GRACE,
			"stopped reading output of a child that never reported its exit"
		]
	);
}

#[test]
fn leader_interrupting_child_leaving_within_grace_is_not_killed() {
	let script = long_running();
	let runner = ScriptedRunner::default().child(&["generate"], script.clone());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| {
			let program = program("generate").interrupt_leader();
			session.run(label!("generate"), None, program).await
		},
	);
	assert_eq!(script.signal_list(), [(second(1), Signal::Interrupt)]);
	assert_eq!(
		finished_list(&run.record_list),
		[(at(1000), killed(1000, Signal::Interrupt))]
	);
	assert_eq!(debug_message_list(&run.record_list), Vec::<String>::new());
}

#[test]
fn leader_child_interrupting_child_gets_the_interrupt_then_the_kill() {
	let script = long_running().with_group_gone();
	let runner = ScriptedRunner::default().child(&["strace"], script.clone());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| {
			let program = program("strace").interrupt_leader_child();
			session.run(label!("strace"), None, program).await
		},
	);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Interrupt), (second(6), Signal::Kill)]
	);
	assert_eq!(
		debug_message_list(&run.record_list)[..2],
		[
			"cannot send Interrupt to the leader: No such process (os error 3)",
			KILL_AFTER_GRACE,
		]
	);
}

#[test]
fn gone_leader_is_still_killed_with_its_group_after_grace() {
	let script = long_running().with_group_gone();
	let runner = ScriptedRunner::default().child(&["generate"], script.clone());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| {
			let program = program("generate").interrupt_leader();
			session.run(label!("generate"), None, program).await
		},
	);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Interrupt), (second(6), Signal::Kill)]
	);
	assert_eq!(
		debug_message_list(&run.record_list)[..2],
		[
			"cannot send Interrupt to the leader: No such process (os error 3)",
			KILL_AFTER_GRACE,
		]
	);
}
