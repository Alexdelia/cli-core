use crate::test_support::leader_log::{
	PREFIX, appended, leader_started, on_task, output, released_after, started, task_event_list,
	task_started,
};
use crate::test_support::paused_session::paused_session;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::task_record::run_started;
use jiff::Timestamp;
use std::cell::Cell;
use ui::test_support::run_input::at;
use ui::{
	ChildExit, ChildLine, Event, Level, Record, SCHEMA, Stream, TaskOutcome, TerminalSize, label,
	prose, resource,
};

fn appended_later() -> Vec<Record> {
	[second_task_tail(), third_task_list(), fourth_task_list()].concat()
}

fn second_task_tail() -> Vec<Record> {
	vec![
		on_task(
			2,
			2020,
			Event::TaskPartial {
				stream: Stream::Stderr,
				line: ChildLine::new("3/8"),
			},
		),
		on_task(2, 2030, output("second")),
		on_task(
			2,
			3500,
			Event::TaskFinished {
				outcome: TaskOutcome::Passed,
				duration_ms: 1500,
				exit: Some(ChildExit::Code(0)),
			},
		),
	]
}

fn third_task_list() -> Vec<Record> {
	vec![
		started(3, 3600, PREFIX),
		on_task(3, 3610, Event::Info(vec![resource::label(label!("cache"))])),
		on_task(3, 3620, Event::Tick),
		on_task(3, 3630, Event::Warn(prose!("slow").into())),
		on_task(
			3,
			3635,
			Event::TaskFact {
				fact: prose!("known"),
			},
		),
		on_task(3, 3640, Event::Error(prose!("flaky").into())),
		on_task(
			3,
			3650,
			Event::Debug {
				level: Level::Debug,
				target: "proc".to_owned(),
				message: "spawned".to_owned(),
			},
		),
		on_task(3, 3652, Event::Resized(TerminalSize { rows: 3, cols: 80 })),
		on_task(
			3,
			3654,
			Event::Summary {
				cached: None,
				failed: None,
				outcome: TaskOutcome::Passed,
				passed: 1,
				skipped: None,
				total: 1,
				duration_ms: 54,
				waiting: 0,
			},
		),
	]
}

fn fourth_task_list() -> Vec<Record> {
	vec![
		started(4, 3660, "seed-sql"),
		on_task(
			4,
			4360,
			Event::TaskFinished {
				outcome: TaskOutcome::Failed,
				duration_ms: 700,
				exit: Some(ChildExit::Code(2)),
			},
		),
		on_task(1, 3700, output("still outside")),
	]
}

fn echoed_list() -> Vec<(u32, Event)> {
	vec![
		(0, task_started("seed-template")),
		(0, output("first")),
		(
			0,
			Event::TaskPartial {
				stream: Stream::Stderr,
				line: ChildLine::new("3/8"),
			},
		),
		(0, output("second")),
		(
			0,
			Event::TaskFinished {
				outcome: TaskOutcome::Passed,
				duration_ms: 1500,
				exit: Some(ChildExit::Code(0)),
			},
		),
		(1, task_started(PREFIX)),
		(1, Event::Info(vec![resource::label(label!("cache"))])),
		(1, Event::Tick),
		(1, Event::Warn(prose!("slow").into())),
		(
			1,
			Event::TaskFact {
				fact: prose!("known"),
			},
		),
		(1, Event::Warn(prose!("flaky").into())),
		(2, task_started("seed-sql")),
		(
			2,
			Event::TaskFinished {
				outcome: TaskOutcome::Skipped,
				duration_ms: 700,
				exit: None,
			},
		),
		(
			1,
			Event::TaskFinished {
				outcome: TaskOutcome::Skipped,
				duration_ms: 200,
				exit: None,
			},
		),
	]
}

#[test]
fn followed_echoes_the_leader_group_started_since_its_start() {
	let leader = tempfile::tempdir().unwrap();
	let dir = leader.path();
	appended(
		dir,
		&[
			run_started(SCHEMA),
			started(0, 0, "seed-generate"),
			on_task(0, 10, output("before")),
			started(1, 2000, "api-build"),
			on_task(1, 2010, output("outside")),
			started(2, 2000, "seed-template"),
			on_task(2, 2010, output("first")),
		],
	);
	let call = Cell::new(0_u32);
	let released = || {
		call.set(call.get().saturating_add(1));
		if call.get() == 1 {
			appended(dir, &appended_later());
		}
		call.get() > 1
	};
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		session
			.followed(dir, PREFIX, leader_started(), &released)
			.await
	});
	run.end.value.unwrap();
	assert_eq!(task_event_list(&run.record_list), echoed_list());
	assert_eq!(run.end.outcome, TaskOutcome::Passed);
}

#[test]
fn silent_echoed_task_keeps_the_follower_heartbeat() {
	let leader = tempfile::tempdir().unwrap();
	let dir = leader.path();
	appended(
		dir,
		&[run_started(SCHEMA), started(0, 2000, "seed-generate")],
	);
	let released = released_after(25);
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		session
			.followed(dir, PREFIX, leader_started(), &released)
			.await
	});
	run.end.value.unwrap();
	let run_tick_list: Vec<Timestamp> = run
		.record_list
		.iter()
		.filter(|record| record.task.is_none() && record.event == Event::Tick)
		.map(|record| record.at)
		.collect();
	assert_eq!(run_tick_list, [at(1000), at(2000)]);
}

#[test]
fn followed_waits_for_a_leader_log_not_written_yet() {
	let leader = tempfile::tempdir().unwrap();
	let dir = leader.path().to_path_buf();
	let call = Cell::new(0_u32);
	let released = || {
		call.set(call.get().saturating_add(1));
		if call.get() == 2 {
			appended(
				&dir,
				&[run_started(SCHEMA), started(0, 2000, "seed-generate")],
			);
		}
		call.get() > 3
	};
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		session
			.followed(&dir, PREFIX, leader_started(), &released)
			.await
	});
	run.end.value.unwrap();
	assert_eq!(
		task_event_list(&run.record_list)[0],
		(0, task_started("seed-generate"))
	);
}
