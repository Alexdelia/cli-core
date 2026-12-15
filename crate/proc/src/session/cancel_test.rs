use std::cell::Cell;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;
use ui::test_support::failing_writer::failing_event_opener;
use ui::test_support::run_input::at;
use ui::test_support::screen::{history_in, wrapped_row_list};
use ui::{ChildExit, ChildLine, Event, Record, Stream, TaskOutcome, TerminalSize, label};

use crate::error::ProcError;
use crate::program::Program;
use crate::runner::Signal;
use crate::signal_source::Interrupt;
use crate::test_support::debug_record::debug_message_list;
use crate::test_support::event_kind::{
	is_debug, is_task_finished, is_task_output, is_task_started,
};
use crate::test_support::marking::marking;
use crate::test_support::paused_session::{
	paused_session_held, paused_session_held_within, paused_session_interrupted,
	paused_session_listening, paused_session_with_event_opener, paused_tty_session,
};
use crate::test_support::refused_interrupt::RefusedInterrupt;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_interrupt::ScriptedInterrupt;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::summary_outcome::summary_outcome;

const STOPPED_AFTER_EXIT: &str = "stopped reading output held after exit";
const KILL_AFTER_GRACE: &str = "killing the process group cause=\"grace expired\"";
const KILL_ON_SECOND_INTERRUPT: &str = "killing the process group cause=\"second interrupt\"";

const TTY_SIZE: TerminalSize = TerminalSize { rows: 3, cols: 200 };
const FILLING_LINE: &str = "0123456789";
const BUDGET_LIMIT: usize = FILLING_LINE.len() + size_of::<ChildLine>();

fn millisecond(count: u64) -> Duration {
	Duration::from_millis(count)
}

fn second(count: u64) -> Duration {
	Duration::from_secs(count)
}

fn program(name: &str) -> Program {
	Program::new(name, "/")
}

fn long_running() -> ScriptedChild {
	ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["working"])
		.exit(second(60), Some(ChildExit::Code(0)))
}

fn event_list(record_list: &[Record]) -> Vec<Event> {
	record_list
		.iter()
		.map(|record| record.event.clone())
		.collect()
}

fn finished_list(record_list: &[Record]) -> Vec<(Timestamp, Event)> {
	record_list
		.iter()
		.filter(|record| is_task_finished(&record.event))
		.map(|record| (record.at, record.event.clone()))
		.collect()
}

fn killed(duration_ms: u64, signal: Signal) -> Event {
	Event::TaskFinished {
		outcome: TaskOutcome::Failed,
		duration_ms,
		exit: Some(ChildExit::Signal(signal.number())),
	}
}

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
				failed: None,
				outcome: TaskOutcome::Failed,
				passed: 0,
				total: 1,
				duration_ms: 2000,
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

#[test]
fn terminate_forwards_terminate() {
	for interrupt in [Interrupt::Terminate, Interrupt::Hangup] {
		let script = long_running();
		let runner = ScriptedRunner::default().child(&["serve"], script.clone());
		let run =
			paused_session_interrupted(&runner, vec![(second(1), interrupt)], async |session| {
				session.run(label!("serve"), None, program("serve")).await
			});
		assert_eq!(script.signal_list(), [(second(1), Signal::Terminate)]);
		assert_eq!(run.end.interrupt, Some(interrupt));
	}
}

#[test]
fn run_after_cancel_spawns_nothing() {
	let runner = ScriptedRunner::default()
		.child(
			&["rev-parse"],
			ScriptedChild::default().exit(millisecond(500), Some(ChildExit::Code(0))),
		)
		.child(&["commit"], long_running());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| {
			let timer = SystemClock::at(at(0));
			let first = session
				.run(label!("rev-parse"), None, program("rev-parse"))
				.await
				.unwrap();
			timer.sleep(second(2)).await;
			let second = session.run(label!("commit"), None, program("commit")).await;
			(first, second)
		},
	);
	let (first, second) = run.end.value;
	assert_eq!(first.outcome, TaskOutcome::Passed);
	assert_eq!(second, Err(ProcError::Cancelled));
	assert_eq!(runner.spawn_list(), [vec!["rev-parse".to_owned()]]);
	let started_count = run
		.record_list
		.iter()
		.filter(|record| is_task_started(&record.event))
		.count();
	assert_eq!(started_count, 1);
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
	assert_eq!(summary_outcome(&run.record_list), Some(TaskOutcome::Failed));
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
}

#[test]
fn cancelled_run_ends_with_summary() {
	let runner = ScriptedRunner::default().child(&["serve"], long_running());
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
			killed(1000, Signal::Interrupt),
			Event::Summary {
				failed: None,
				outcome: TaskOutcome::Failed,
				passed: 0,
				total: 1,
				duration_ms: 1000,
			},
		]
	);
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
	assert_eq!(run.end.value.unwrap().outcome, TaskOutcome::Failed);
}

#[test]
fn cancelled_run_erases_live_region() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["one", "two"])
		.chunk(millisecond(300), Stream::Stderr, &["three"])
		.exit(second(60), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["serve"], script);
	let tty = paused_tty_session(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		TTY_SIZE,
		async |session| session.run(label!("serve"), None, program("serve")).await,
	);
	let history = history_in(TTY_SIZE, &tty.screen).unwrap();
	let pointer = tty
		.run_log
		.lines()
		.find_map(|line| line.strip_prefix("serve = "))
		.unwrap();
	assert!(pointer.ends_with("/serve.log"), "{}", tty.run_log);
	let mut expected: Vec<String> = ["RUN  serve", "one", "two", "three"]
		.map(str::to_owned)
		.to_vec();
	expected.extend(wrapped_row_list(pointer, usize::from(TTY_SIZE.cols)));
	expected.extend(["KO   serve      1s 000ms", "KO   0|1/1      1s 000ms"].map(str::to_owned));
	assert_eq!(history, expected);
	assert!(
		tty.run_log.ends_with("KO 0|1/1 1s 000ms\n"),
		"{}",
		tty.run_log
	);
	assert_eq!(tty.run.end.interrupt, Some(Interrupt::Interrupt));
}

#[test]
fn append_failure_cancels_running_child() {
	let script = ScriptedChild::default().flooding_until(second(3600));
	let runner = ScriptedRunner::default().child(&["yes"], script.clone());
	let ended =
		paused_session_with_event_opener(&runner, &failing_event_opener(2), async |session| {
			session.run(label!("yes"), None, program("yes")).await
		});
	assert_eq!(
		format!("{:?}", ended.unwrap_err()),
		"Log(Append(Kind(StorageFull)))"
	);
	assert_eq!(script.signal_list(), [(Duration::ZERO, Signal::Terminate)]);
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
fn listening_session_runs_its_body() {
	let runner = ScriptedRunner::default();
	let ran = Cell::new(false);
	let silent = ScriptedInterrupt::new(Vec::new());
	let ended = paused_session_listening(&runner, &silent, marking(&ran));
	assert_eq!(ended.unwrap().interrupt, None);
	assert!(ran.get());
}

#[test]
fn refused_listen_runs_no_body() {
	let runner = ScriptedRunner::default();
	let ran = Cell::new(false);
	let ended = paused_session_listening(&runner, &RefusedInterrupt, marking(&ran));
	assert_eq!(
		format!("{:?}", ended.unwrap_err()),
		"Listen(Kind(PermissionDenied))"
	);
	assert!(!ran.get());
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

#[test]
fn interrupt_is_heard_while_waiting() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &[FILLING_LINE])
		.chunk(millisecond(0), Stream::Stdout, &["waiting"])
		.exit(second(60), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session_held_within(
		&runner,
		vec![(second(1), Interrupt::Terminate)],
		BUDGET_LIMIT,
		async |session| session.run(label!("serve"), None, program("serve")).await,
	)
	.run;
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Terminate), (second(6), Signal::Kill)]
	);
	assert_eq!(script.poll_count(), 2);
	let output_list: Vec<Event> = event_list(&run.record_list)
		.into_iter()
		.filter(is_task_output)
		.collect();
	assert_eq!(
		output_list,
		[Event::TaskOutput {
			stream: Stream::Stdout,
			line: ChildLine::new(FILLING_LINE),
		}]
	);
}

#[test]
fn proceed_is_refused_once_interrupted() {
	let runner = ScriptedRunner::default();
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| {
			let before = session.proceed();
			SystemClock::at(at(0)).sleep(second(2)).await;
			(before, session.proceed())
		},
	);
	assert_eq!(run.end.value, (Ok(()), Err(ProcError::Cancelled)));
}

#[test]
fn cancel_stops_each_running_task_without_an_interrupt() {
	let script = long_running();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session_interrupted(&runner, Vec::new(), async |session| {
		let serving = session.run(label!("serve"), None, program("serve"));
		let cancelled = async {
			session.clock().sleep(second(2)).await;
			session.cancel();
		};
		let (served, ()) = tokio::join!(serving, cancelled);
		(served.map(|finished| finished.outcome), session.proceed())
	});
	assert_eq!(script.signal_list(), [(second(2), Signal::Terminate)]);
	assert_eq!(
		run.end.value,
		(Ok(TaskOutcome::Failed), Err(ProcError::Cancelled))
	);
	assert_eq!(run.end.interrupt, None);
}

#[test]
fn cancelled_resolves_at_the_interrupt() {
	let runner = ScriptedRunner::default();
	let run = paused_session_interrupted(
		&runner,
		vec![(second(3), Interrupt::Terminate)],
		async |session| {
			session.cancelled().await;
			session.clock().elapsed()
		},
	);
	assert_eq!(run.end.value, second(3));
}
