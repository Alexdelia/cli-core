use std::io;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;
use ui::resource::Command;
use ui::test_support::failing_writer::failing_event_opener;
use ui::test_support::run_input::at;
use ui::test_support::screen::history_in;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{
	ChildExit, Event, Notice, TaskId, TaskOutcome, TerminalSize, TransformId, label, prose,
	resource,
};

use crate::program::Program;
use crate::test_support::paused_session::{
	paused_session, paused_session_through, paused_session_with_event_opener, paused_tty_session,
};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_interrupt::ScriptedInterrupt;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;

const TTY_SIZE: TerminalSize = TerminalSize { rows: 3, cols: 200 };

fn check_started() -> Event {
	Event::TaskStarted {
		label: label!("check"),
		command: Some(Command::from(&["docker", "info"][..])),
		transform: vec![TransformId::Default],
		invocation: None,
	}
}

#[test]
fn session_records_message_and_task_handle() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let timer = SystemClock::at(at(0));
		let command = Command::from(&["docker", "info"][..]);
		let task = session.task(label!("check"), Some(command)).unwrap();
		let id = task.id();
		session.info(Some(id), vec![resource::label(label!("cache"))]);
		timer.sleep(Duration::from_millis(1250)).await;
		session.warn(None, prose!("slow"));
		session.error(Some(id), prose!("flaky"));
		assert_eq!(task.finish(TaskOutcome::Passed), id);
	});
	assert_eq!(run.end.outcome, TaskOutcome::Passed);
	assert_eq!(run.end.interrupt, None);
	let event_list: Vec<(Timestamp, Event)> = run
		.record_list
		.into_iter()
		.map(|record| (record.at, record.event))
		.collect();
	assert_eq!(
		event_list[1..],
		[
			(at(0), check_started()),
			(at(0), Event::Info(vec![resource::label(label!("cache"))])),
			(at(1000), Event::Tick),
			(at(1250), Event::Warn(prose!("slow").into())),
			(at(1250), Event::Error(prose!("flaky").into())),
			(
				at(1250),
				Event::TaskFinished {
					outcome: TaskOutcome::Passed,
					duration_ms: 1250,
					exit: None,
				}
			),
			(
				at(1250),
				Event::Summary {
					cached: None,
					failed: None,
					outcome: TaskOutcome::Passed,
					passed: 1,
					skipped: None,
					total: 1,
					duration_ms: 1250,
					waiting: 0,
				}
			),
		]
	);
}

#[test]
fn session_records_the_help_of_a_warning_and_an_error() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		session.warn_with_help(None, prose!("slow"), prose!("wait"));
		session.error_with_help(None, prose!("flaky"), prose!("retry"));
	});
	let notice_list: Vec<Event> = run
		.record_list
		.into_iter()
		.map(|record| record.event)
		.filter(|event| matches!(event, Event::Warn(_) | Event::Error(_)))
		.collect();
	assert_eq!(
		notice_list,
		[
			Event::Warn(Notice {
				prose: prose!("slow"),
				help: Some(prose!("wait")),
			}),
			Event::Error(Notice {
				prose: prose!("flaky"),
				help: Some(prose!("retry")),
			}),
		]
	);
}

#[test]
fn lost_log_refuses_no_work() {
	let late = ScriptedChild::default().exit(second(1), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["late"], late);
	let run =
		paused_session_with_event_opener(&runner, &failing_event_opener(1), async |session| {
			let task = session.task(label!("probe"), None).unwrap();
			let _id: TaskId = task.finish(TaskOutcome::Passed);
			session.flushed().await;
			session
				.run(label!("late"), None, Program::new("late", "/"))
				.await
		});
	let end = run.unwrap();
	assert_eq!(end.value.unwrap().outcome, TaskOutcome::Passed);
	assert_eq!(end.outcome, TaskOutcome::Passed);
}

#[test]
fn forced_failure_fails_a_run_without_failed_task() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let task = session.task(label!("check"), None).unwrap();
		let _id: TaskId = task.finish(TaskOutcome::Passed);
		session.force_failure();
	});
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
	assert_eq!(
		run.record_list.last().unwrap().event,
		Event::Summary {
			cached: None,
			failed: None,
			outcome: TaskOutcome::Failed,
			passed: 1,
			skipped: None,
			total: 1,
			duration_ms: 0,
			waiting: 0,
		}
	);
}

#[test]
fn work_done_before_the_session_counts_in_the_run_duration() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		session.count_earlier(Duration::from_millis(40));
		SystemClock::at(at(0)).sleep(Duration::from_millis(2)).await;
	});
	assert_eq!(
		run.record_list.last().unwrap().event,
		Event::Summary {
			cached: None,
			failed: None,
			outcome: TaskOutcome::Passed,
			passed: 0,
			skipped: None,
			total: 0,
			duration_ms: 42,
			waiting: 0,
		}
	);
}

#[test]
fn flushed_returns_once_an_earlier_message_is_written() {
	let runner = ScriptedRunner::default();
	let out = SharedBuffer::default();
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let seen = out.clone();
	let run = paused_session_through(&runner, &interrupt, Box::new(out), async |session| {
		session.info(None, vec![resource::label(label!("flushed"))]);
		session.flushed().await;
		seen.text().unwrap()
	});
	assert_eq!(run.end.value, "info: flushed\n");
}

#[test]
fn app_that_cannot_write_its_own_log_loses_the_run_log_once() {
	let tty = paused_tty_session(
		&ScriptedRunner::default(),
		Vec::new(),
		TTY_SIZE,
		async |session| {
			session.log_failed(io::ErrorKind::StorageFull.into());
			session.log_failed(io::ErrorKind::ReadOnlyFilesystem.into());
		},
	);
	assert_eq!(tty.run.end.outcome, TaskOutcome::Passed);
	let history = history_in(TTY_SIZE, &tty.screen).unwrap().concat();
	assert_eq!(history.matches("cannot write run log in").count(), 1);
	assert!(!history.contains("read-only"), "{history}");
}
