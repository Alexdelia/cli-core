use crate::error::ProcError;
use crate::runner::Signal;
use crate::session::End;
use crate::signal_source::Interrupt;
use crate::test_support::cancel_script::{event_list, killed};
use crate::test_support::event_kind::{is_task_output, is_task_started};
use crate::test_support::marking::marking;
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::{
	paused_session_held_within, paused_session_interrupted, paused_session_listening,
	paused_session_with_event_opener, paused_tty_session,
};
use crate::test_support::refused_interrupt::RefusedInterrupt;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_interrupt::ScriptedInterrupt;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{long_running, program};
use crate::test_support::summary_outcome::summary_outcome;
use clock::{Clock as _, SystemClock};
use std::cell::Cell;
use ui::test_support::failing_writer::failing_event_opener;
use ui::test_support::run_input::at;
use ui::test_support::screen::{history_in, wrapped_row_list};
use ui::{ChildExit, ChildLine, Event, Stream, TaskOutcome, TerminalSize, label};

const TTY_SIZE: TerminalSize = TerminalSize { rows: 3, cols: 200 };

const FILLING_LINE: &str = "0123456789";

const BUDGET_LIMIT: usize = FILLING_LINE.len() + size_of::<ChildLine>();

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
				cached: None,
				failed: None,
				outcome: TaskOutcome::Failed,
				passed: 0,
				skipped: None,
				total: 1,
				duration_ms: 1000,
				waiting: 0,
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
fn lost_log_stops_no_running_child() {
	let script = ScriptedChild::default()
		.chunk(second(1), Stream::Stdout, &["first"])
		.exit(second(2), Some(ChildExit::Code(3)));
	let runner = ScriptedRunner::default().child(&["build"], script.clone());
	let run =
		paused_session_with_event_opener(&runner, &failing_event_opener(2), async |session| {
			session.run(label!("build"), None, program("build")).await
		});
	let end = run.unwrap();
	assert_eq!(
		end.value.unwrap().end,
		End::Exited(Some(ChildExit::Code(3)))
	);
	assert_eq!(end.outcome, TaskOutcome::Failed);
	assert_eq!(script.signal_list(), Vec::new());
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
