use crate::error::ProcError;
use crate::signal_source::Interrupt;
use crate::test_support::leader_log::{
	PREFIX, appended, leader_started, on_task, output, released_after, started, task_event_list,
};
use crate::test_support::paused_session::{
	paused_session, paused_session_interrupted, paused_session_with_event_opener,
};
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::task_record::run_started;
use std::fs;
use std::time::Duration;
use ui::test_support::failing_writer::failing_event_opener;
use ui::{ChildExit, Event, SCHEMA, TaskId, TaskOutcome, encode, label};

#[test]
fn released_leader_without_a_log_ends_the_follow() {
	let leader = tempfile::tempdir().unwrap();
	let released = released_after(2);
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		session
			.followed(leader.path(), PREFIX, leader_started(), &released)
			.await
	});
	run.end.value.unwrap();
	assert_eq!(
		task_event_list(&run.record_list),
		Vec::<(u32, Event)>::new()
	);
}

#[test]
fn broken_leader_log_is_returned_once_released() {
	let leader = tempfile::tempdir().unwrap();
	let dir = leader.path();
	fs::write(
		dir.join("events.jsonl"),
		format!("{}\nnot a record\n", encode(&run_started(SCHEMA))),
	)
	.unwrap();
	let released = released_after(2);
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		session
			.followed(dir, PREFIX, leader_started(), &released)
			.await
	});
	assert_eq!(
		run.end.value.unwrap_err().to_string(),
		format!(
			"invalid record at line 2 of {}",
			dir.join("events.jsonl").display()
		)
	);
}

#[test]
fn unreadable_leader_dir_is_returned_once_released() {
	let leader = tempfile::tempdir().unwrap();
	let not_a_dir = leader.path().join("run");
	fs::write(&not_a_dir, "").unwrap();
	let released = released_after(1);
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		session
			.followed(&not_a_dir, PREFIX, leader_started(), &released)
			.await
	});
	let error = run.end.value.unwrap_err().to_string();
	let unreadable = format!(
		"cannot read the event log {}: ",
		not_a_dir.join("events.jsonl").display()
	);
	assert!(error.starts_with(&unreadable), "{error}");
}

#[test]
fn ctrl_c_ends_the_follow_and_skips_the_open_task() {
	let leader = tempfile::tempdir().unwrap();
	let dir = leader.path();
	appended(
		dir,
		&[run_started(SCHEMA), started(0, 2000, "seed-generate")],
	);
	let never = || false;
	let runner = ScriptedRunner::default();
	let run = paused_session_interrupted(
		&runner,
		vec![(Duration::from_secs(1), Interrupt::Interrupt)],
		async |session| {
			let followed = session
				.followed(dir, PREFIX, leader_started(), &never)
				.await;
			(followed.is_ok(), session.proceed())
		},
	);
	assert_eq!(run.end.value, (true, Err(ProcError::Cancelled)));
	assert_eq!(
		task_event_list(&run.record_list).pop(),
		Some((
			0,
			Event::TaskFinished {
				outcome: TaskOutcome::Skipped,
				duration_ms: 1000,
				exit: None,
			}
		))
	);
}

#[test]
fn follower_without_a_log_still_ends_the_follow() {
	let leader = tempfile::tempdir().unwrap();
	let dir = leader.path();
	appended(
		dir,
		&[
			run_started(SCHEMA),
			started(0, 2000, "seed-generate"),
			on_task(0, 2010, output("first")),
		],
	);
	let released = released_after(1);
	let runner = ScriptedRunner::default();
	let run =
		paused_session_with_event_opener(&runner, &failing_event_opener(1), async |session| {
			let _probe: TaskId = session
				.task(label!("probe"), None)
				.unwrap()
				.finish(TaskOutcome::Passed);
			session
				.followed(dir, PREFIX, leader_started(), &released)
				.await
		});
	run.unwrap().value.unwrap();
}

#[test]
fn record_appended_just_after_release_shows_its_real_outcome() {
	let leader = tempfile::tempdir().unwrap();
	let dir = leader.path();
	appended(
		dir,
		&[run_started(SCHEMA), started(0, 2000, "seed-generate")],
	);
	let released = released_after(1);
	let finished = Event::TaskFinished {
		outcome: TaskOutcome::Passed,
		duration_ms: 500,
		exit: Some(ChildExit::Code(0)),
	};
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let followed = session.followed(dir, PREFIX, leader_started(), &released);
		let finished_late = async {
			session.clock().sleep(Duration::from_millis(150)).await;
			appended(dir, &[on_task(0, 2500, finished.clone())]);
		};
		tokio::join!(followed, finished_late).0
	});
	run.end.value.unwrap();
	assert_eq!(task_event_list(&run.record_list).pop(), Some((0, finished)));
}
