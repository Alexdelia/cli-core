use crate::runner::Signal;
use crate::signal_source::Interrupt;
use crate::test_support::cancel_script::{KILL_AFTER_GRACE, STOPPED_AFTER_EXIT, killed};
use crate::test_support::debug_record::debug_message_list;
use crate::test_support::event_kind::is_debug;
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::{paused_session_held, paused_session_interrupted};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{finished_list, long_running, program};
use jiff::Timestamp;
use ui::test_support::run_input::at;
use ui::{ChildExit, label};

const KILL_ON_SECOND_INTERRUPT: &str = "killing the process group cause=\"second interrupt\"";

#[test]
fn second_interrupt_kills_now() {
	let script = long_running().ignoring_interrupt();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session_held(
		&runner,
		vec![
			(second(1), Interrupt::Interrupt),
			(millisecond(1500), Interrupt::Interrupt),
		],
		async |session| session.run(label!("serve"), None, program("serve")).await,
	)
	.run;
	assert_eq!(
		script.signal_list(),
		[
			(second(1), Signal::Interrupt),
			(millisecond(1500), Signal::Kill)
		]
	);
	assert_eq!(
		finished_list(&run.record_list),
		[(at(1500), killed(1500, Signal::Kill))]
	);
	assert_eq!(
		debug_message_list(&run.record_list),
		[
			KILL_ON_SECOND_INTERRUPT,
			"dropped 1 output lines after a second interrupt"
		]
	);
}

#[test]
fn interrupt_during_leftover_grace_adds_no_signal() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.holding_output_open();
	let runner = ScriptedRunner::default().child(&["adb"], script.clone());
	let run = paused_session_held(
		&runner,
		vec![
			(second(1), Interrupt::Interrupt),
			(second(2), Interrupt::Interrupt),
		],
		async |session| session.run(label!("adb"), None, program("adb")).await,
	)
	.run;
	assert_eq!(
		script.signal_list(),
		[
			(millisecond(100), Signal::Terminate),
			(second(2), Signal::Kill)
		]
	);
	assert_eq!(
		finished_list(&run.record_list)
			.into_iter()
			.map(|(at, _)| at)
			.collect::<Vec<_>>(),
		[at(2100)]
	);
}

#[test]
fn kill_debug_record_is_stamped_when_emitted() {
	let script = long_running().ignoring_interrupt();
	let runner = ScriptedRunner::default().child(&["serve"], script);
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| session.run(label!("serve"), None, program("serve")).await,
	);
	let debug_at_list: Vec<Timestamp> = run
		.record_list
		.iter()
		.filter(|record| is_debug(&record.event))
		.map(|record| record.at)
		.collect();
	assert_eq!(debug_at_list, [at(6000)]);
}

#[test]
fn second_interrupt_stops_reading_a_gone_group_now() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.holding_output_open()
		.with_group_gone();
	let runner = ScriptedRunner::default().child(&["adb"], script.clone());
	let run = paused_session_held(
		&runner,
		vec![
			(second(1), Interrupt::Interrupt),
			(second(2), Interrupt::Interrupt),
		],
		async |session| session.run(label!("adb"), None, program("adb")).await,
	)
	.run;
	assert_eq!(
		script.signal_list(),
		[(millisecond(100), Signal::Terminate)]
	);
	assert_eq!(
		finished_list(&run.record_list)
			.into_iter()
			.map(|(at, _)| at)
			.collect::<Vec<_>>(),
		[at(2000)]
	);
	assert_eq!(
		debug_message_list(&run.record_list),
		[
			"cannot send Terminate to the process group: No such process (os error 3)",
			STOPPED_AFTER_EXIT,
			"dropped 0 output lines after a second interrupt"
		]
	);
}

#[test]
fn second_interrupt_stops_draining_after_grace_kill_now() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.holding_output_open();
	let runner = ScriptedRunner::default().child(&["adb"], script.clone());
	let run = paused_session_held(
		&runner,
		vec![
			(millisecond(5150), Interrupt::Interrupt),
			(millisecond(5150), Interrupt::Interrupt),
		],
		async |session| session.run(label!("adb"), None, program("adb")).await,
	)
	.run;
	assert_eq!(
		script.signal_list(),
		[
			(millisecond(100), Signal::Terminate),
			(millisecond(5100), Signal::Kill)
		]
	);
	assert_eq!(
		finished_list(&run.record_list)
			.into_iter()
			.map(|(at, _)| at)
			.collect::<Vec<_>>(),
		[at(5150)]
	);
}

#[test]
fn group_lingering_after_a_cancelled_exit_is_killed_after_grace() {
	let script = long_running().with_lingering_group();
	let runner = ScriptedRunner::default().child(&["bash"], script.clone());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| session.run(label!("bash"), None, program("bash")).await,
	);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Interrupt), (second(6), Signal::Kill)]
	);
	assert_eq!(
		finished_list(&run.record_list),
		[(at(6000), killed(1000, Signal::Interrupt))]
	);
	assert_eq!(debug_message_list(&run.record_list), [KILL_AFTER_GRACE]);
}

#[test]
fn group_lingering_after_a_cancelled_exit_is_killed_on_second_interrupt() {
	let script = long_running().with_lingering_group();
	let runner = ScriptedRunner::default().child(&["bash"], script.clone());
	let run = paused_session_held(
		&runner,
		vec![
			(second(1), Interrupt::Interrupt),
			(second(2), Interrupt::Interrupt),
		],
		async |session| session.run(label!("bash"), None, program("bash")).await,
	)
	.run;
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Interrupt), (second(2), Signal::Kill)]
	);
	assert_eq!(
		finished_list(&run.record_list),
		[(at(2000), killed(1000, Signal::Interrupt))]
	);
}
