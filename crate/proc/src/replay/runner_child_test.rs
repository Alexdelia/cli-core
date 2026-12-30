use crate::runner::{ChildEvent, Runner as _, Signal, SpawnErrorKind};
use crate::session::RunBound;
use crate::test_support::argv_program::program;
use crate::test_support::child_chunk::child_chunk;
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::paused_session;
use crate::test_support::replay_record::{clock, exit, replay, served, spawn_error};
use crate::test_support::task_record::{
	task_finished, task_output, task_partial, task_started, task_started_without_invocation,
};
use clock::Clock as _;
use ui::test_support::run_input::at;
use ui::{
	ChildExit, Event, Level, Record, Stream, TaskId, TaskOutcome, TerminalSize, label, prose,
};

#[tokio::test(start_paused = true)]
async fn replay_signal_exits_with_forwarded_signal() {
	let replay = replay(vec![
		task_started(0, 0, &["serve"], "/"),
		task_output(0, 0, Stream::Stdout, "a"),
		task_output(0, 100, Stream::Stdout, "b"),
		task_finished(0, 500, 500, Some(ChildExit::Code(0))),
	]);
	let clock = clock();
	let mut child = replay.spawn(&program(&["serve"]), None, &clock).unwrap();
	assert_eq!(
		child.next().await,
		Some(ChildEvent::Chunk(child_chunk(Stream::Stdout, &["a"])))
	);
	clock.sleep(millisecond(50)).await;
	child.signal(Signal::Terminate).unwrap();
	assert_eq!(
		served(&clock, child.as_mut()).await,
		[(
			millisecond(50),
			ChildEvent::Exited(Some(ChildExit::Signal(15)))
		)]
	);
	child.signal(Signal::Kill).unwrap();
	assert_eq!(child.next().await, None);
}

#[test]
fn replay_takes_no_input() {
	let replay = replay(vec![
		task_started(0, 0, &["serve"], "/"),
		task_finished(0, 200, 200, Some(ChildExit::Code(0))),
	]);
	let clock = clock();
	let mut child = replay.spawn(&program(&["serve"]), None, &clock).unwrap();
	assert!(child.take_input().is_none());
}

#[tokio::test(start_paused = true)]
async fn replay_ignores_resize() {
	let replay = replay(vec![
		task_started(0, 0, &["serve"], "/"),
		task_output(0, 100, Stream::Stdout, "a"),
		task_finished(0, 200, 200, Some(ChildExit::Code(0))),
	]);
	let clock = clock();
	let mut child = replay.spawn(&program(&["serve"]), None, &clock).unwrap();
	child
		.resize(TerminalSize {
			rows: 30,
			cols: 100,
		})
		.unwrap();
	assert_eq!(
		served(&clock, child.as_mut()).await,
		[
			(
				millisecond(100),
				ChildEvent::Chunk(child_chunk(Stream::Stdout, &["a"]))
			),
			(millisecond(200), exit(0)),
		]
	);
}

#[tokio::test(start_paused = true)]
async fn replay_recorded_spawn_failure_is_not_found() {
	let replay = replay(vec![
		task_started(0, 0, &["missing"], "/"),
		task_finished(0, 0, 0, None),
	]);
	let error = spawn_error(&replay, &program(&["missing"]));
	assert_eq!(error.kind, SpawnErrorKind::NotFound);
	assert_eq!(error.source.raw_os_error(), Some(2_i32));
	assert_eq!(replay.unconsumed(), Vec::<Vec<String>>::new());
}

#[tokio::test(start_paused = true)]
async fn replay_task_without_exit_serves_its_line() {
	let replay = replay(vec![
		task_started(0, 0, &["hold"], "/"),
		task_output(0, 100, Stream::Stdout, "a"),
		task_finished(0, 5200, 5200, None),
	]);
	let clock = clock();
	let mut child = replay.spawn(&program(&["hold"]), None, &clock).unwrap();
	assert_eq!(
		served(&clock, child.as_mut()).await,
		[
			(
				millisecond(100),
				ChildEvent::Chunk(child_chunk(Stream::Stdout, &["a"]))
			),
			(millisecond(5200), ChildEvent::Exited(None)),
		]
	);
}

#[tokio::test(start_paused = true)]
async fn replay_child_has_exited_once_its_exit_is_due() {
	let replay = replay(vec![
		task_started(0, 0, &["serve"], "/"),
		task_output(0, 100, Stream::Stdout, "a"),
		task_finished(0, 200, 200, Some(ChildExit::Code(0))),
	]);
	let clock = clock();
	let mut child = replay.spawn(&program(&["serve"]), None, &clock).unwrap();
	clock.sleep(millisecond(199)).await;
	assert!(!child.has_exited());
	clock.sleep(millisecond(1)).await;
	assert!(child.has_exited());
	assert_eq!(served(&clock, child.as_mut()).await.len(), 2);
	assert!(child.has_exited());
}

#[test]
fn replayed_exit_at_the_limit_wins() {
	let replay = replay(vec![
		task_started(0, 0, &["serve"], "/"),
		task_finished(0, 58, 58, Some(ChildExit::Code(0))),
	]);
	let run = paused_session(&replay, async |session| {
		let bound = RunBound {
			limit: Some(millisecond(58)),
			..RunBound::default()
		};
		session
			.run_bounded(label!("serve"), None, program(&["serve"]), bound)
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Passed);
}

#[test]
fn replay_child_reports_no_process() {
	let replay = replay(vec![
		task_started(0, 0, &["serve"], "/"),
		task_finished(0, 0, 0, Some(ChildExit::Code(0))),
	]);
	let clock = clock();
	let child = replay.spawn(&program(&["serve"]), None, &clock).unwrap();
	assert_eq!(child.pid(), None);
	assert!(!child.group_alive());
}

#[tokio::test(start_paused = true)]
async fn replay_ignores_events_that_are_not_child_lines() {
	let ignored = |event: Event| Record {
		seq: 0,
		at: at(0),
		task: Some(TaskId(0)),
		event,
	};
	let replay = replay(vec![
		task_started(0, 0, &["build"], "/"),
		ignored(Event::Tick),
		ignored(Event::Info(Vec::new())),
		ignored(Event::TaskFact {
			fact: prose!("known"),
		}),
		ignored(Event::Debug {
			level: Level::Debug,
			message: "demo".to_owned(),
			target: "proc".to_owned(),
		}),
		ignored(Event::Summary {
			cached: None,
			failed: None,
			duration_ms: 0,
			outcome: TaskOutcome::Passed,
			passed: 1,
			skipped: None,
			total: 1,
			waiting: 0,
		}),
		task_finished(0, 0, 0, Some(ChildExit::Code(0))),
	]);
	let clock = clock();
	let mut child = replay.spawn(&program(&["build"]), None, &clock).unwrap();
	assert_eq!(child.next().await, Some(exit(0)));
}

#[tokio::test(start_paused = true)]
async fn replay_skips_a_task_without_invocation() {
	let tick = Record {
		seq: 0,
		at: at(0),
		task: Some(TaskId(1)),
		event: Event::Tick,
	};
	let replay = replay(vec![
		task_started_without_invocation(0, 0),
		task_output(0, 0, Stream::Stdout, "not a child line"),
		task_partial(0, 0, Stream::Stdout, "not a child partial"),
		task_finished(0, 0, 0, Some(ChildExit::Code(1))),
		task_started(1, 0, &["build"], "/"),
		tick,
		task_output(7, 0, Stream::Stdout, "unknown task"),
		task_finished(7, 0, 0, Some(ChildExit::Code(1))),
		task_output(1, 0, Stream::Stdout, "built"),
		task_finished(1, 0, 0, Some(ChildExit::Code(0))),
	]);
	assert_eq!(replay.unconsumed(), [vec!["build"]]);
	let clock = clock();
	let mut child = replay.spawn(&program(&["build"]), None, &clock).unwrap();
	let event_list: Vec<ChildEvent> = served(&clock, child.as_mut())
		.await
		.into_iter()
		.map(|(_, event)| event)
		.collect();
	assert_eq!(
		event_list,
		[
			ChildEvent::Chunk(child_chunk(Stream::Stdout, &["built"])),
			exit(0)
		]
	);
}
