use std::cell::Cell;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;
use ui::test_support::failing_writer::failing_event_opener;
use ui::test_support::run_input::at;
use ui::{
	ChildExit, ChildLine, Event, Level, Record, SCHEMA, Stream, TaskId, TaskOutcome, TerminalSize,
	TransformId, encode, label, prose, resource,
};

use crate::error::ProcError;
use crate::signal_source::Interrupt;
use crate::test_support::paused_session::{
	paused_session, paused_session_interrupted, paused_session_with_event_opener,
};
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::task_record::run_started;

const PREFIX: &str = "seed";

fn leader_started() -> Timestamp {
	at(1000)
}

fn appended(dir: &Path, record_list: &[Record]) {
	let mut file = OpenOptions::new()
		.create(true)
		.append(true)
		.open(dir.join("events.jsonl"))
		.unwrap();
	for record in record_list {
		file.write_all(format!("{}\n", encode(record)).as_bytes())
			.unwrap();
	}
}

fn on_task(task: u32, millisecond: i64, event: Event) -> Record {
	Record {
		seq: 0,
		at: at(millisecond),
		task: Some(TaskId(task)),
		event,
	}
}

fn started(task: u32, millisecond: i64, name: &str) -> Record {
	on_task(task, millisecond, task_started(name))
}

fn task_started(name: &str) -> Event {
	Event::TaskStarted {
		label: ui::Label::parse(name).unwrap(),
		command: None,
		transform: vec![TransformId::Default],
		invocation: None,
	}
}

fn output(text: &str) -> Event {
	Event::TaskOutput {
		stream: Stream::Stdout,
		line: ChildLine::new(text),
	}
}

fn task_event_list(record_list: &[Record]) -> Vec<(u32, Event)> {
	record_list
		.iter()
		.filter_map(|record| record.task.map(|task| (task.0, record.event.clone())))
		.collect()
}

fn released_after(count: u32) -> impl Fn() -> bool {
	let call = Cell::new(0_u32);
	move || {
		call.set(call.get().saturating_add(1));
		call.get() > count
	}
}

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
				failed: None,
				outcome: TaskOutcome::Passed,
				passed: 1,
				total: 1,
				duration_ms: 54,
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
fn broken_follower_log_still_ends_the_follow() {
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
	let ended =
		paused_session_with_event_opener(&runner, &failing_event_opener(1), async |session| {
			while session.task(label!("probe"), None).is_ok() {}
			session
				.followed(dir, PREFIX, leader_started(), &released)
				.await
		});
	assert_eq!(
		format!("{:?}", ended.unwrap_err()),
		"Log(Append(Kind(StorageFull)))"
	);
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
