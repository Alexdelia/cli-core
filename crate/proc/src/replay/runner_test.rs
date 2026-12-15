use std::ffi::OsString;
use std::io;
use std::iter;
use std::os::unix::ffi::OsStringExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::{Clock, SystemClock};
use ui::test_support::run_input::at;
use ui::{
	ChildExit, ChildLine, Event, Level, Record, SCHEMA, Stream, TaskId, TaskOutcome, TerminalSize,
	label,
};

use super::{Replay, ReplayError};
use crate::error::ProcError;
use crate::program::Program;
use crate::redaction::Redaction;
use crate::runner::{
	Child, ChildChunk, ChildEvent, LocalFuture, Runner, Signal, SpawnError, SpawnErrorKind,
};
use crate::test_support::child_chunk::{child_chunk, partial_chunk};
use crate::test_support::event_file::{event_file, write_event_file};
use crate::test_support::paused_session::paused_session;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::task_record::{
	run_started, task_finished, task_output, task_partial, task_started,
	task_started_without_invocation,
};

fn millisecond(count: u64) -> Duration {
	Duration::from_millis(count)
}

fn clock() -> SystemClock {
	SystemClock::at(at(0))
}

fn program(argv: &[&str]) -> Program {
	Program::new(argv[0], "/").arg_list(&argv[1..])
}

fn replay_redacted(record_list: Vec<Record>, redaction: Redaction) -> Replay {
	let tmp = tempfile::tempdir().unwrap();
	let fixture: Vec<Record> = iter::once(run_started(SCHEMA)).chain(record_list).collect();
	Replay::from_event_file(&event_file(tmp.path(), &fixture), redaction).unwrap()
}

fn replay(record_list: Vec<Record>) -> Replay {
	replay_redacted(record_list, Redaction::new(None, None))
}

fn replay_error(text: &str) -> ReplayError {
	let tmp = tempfile::tempdir().unwrap();
	Replay::from_event_file(
		&write_event_file(tmp.path(), text),
		Redaction::new(None, None),
	)
	.err()
	.unwrap()
}

fn spawn_error(replay: &Replay, program: &Program) -> SpawnError {
	replay.spawn(program, None, &clock()).err().unwrap()
}

fn served<'child>(
	clock: &'child dyn Clock,
	child: &'child mut dyn Child,
) -> LocalFuture<'child, Vec<(Duration, ChildEvent)>> {
	Box::pin(async move {
		let mut event_list = Vec::new();
		while let Some(event) = child.next().await {
			event_list.push((clock.elapsed(), event));
		}
		event_list
	})
}

fn exit(code: i32) -> ChildEvent {
	ChildEvent::Exited(Some(ChildExit::Code(code)))
}

fn exiting_task(task: u32, argv: &[&str], cwd: &str, code: i32) -> [Record; 2] {
	[
		task_started(task, 0, argv, cwd),
		task_finished(task, 0, 0, Some(ChildExit::Code(code))),
	]
}

#[tokio::test(start_paused = true)]
async fn replay_serves_each_line_at_its_recorded_offset() {
	let replay = replay(vec![
		task_started(0, 1000, &["build"], "/"),
		task_output(0, 1000, Stream::Stdout, "a"),
		task_output(0, 1100, Stream::Stdout, "b"),
		task_output(0, 1400, Stream::Stderr, "c"),
		task_finished(0, 1500, 500, Some(ChildExit::Code(3))),
	]);
	let clock = clock();
	clock.sleep(millisecond(2000)).await;
	let mut child = replay.spawn(&program(&["build"]), None, &clock).unwrap();
	assert_eq!(
		served(&clock, child.as_mut()).await,
		[
			(
				millisecond(2000),
				ChildEvent::Chunk(child_chunk(Stream::Stdout, &["a"]))
			),
			(
				millisecond(2100),
				ChildEvent::Chunk(child_chunk(Stream::Stdout, &["b"]))
			),
			(
				millisecond(2400),
				ChildEvent::Chunk(child_chunk(Stream::Stderr, &["c"]))
			),
			(millisecond(2500), exit(3)),
		]
	);
	assert_eq!(clock.elapsed(), millisecond(2500));
}

#[tokio::test(start_paused = true)]
async fn replay_groups_each_line_of_one_read() {
	let replay = replay(vec![
		task_started(0, 0, &["build"], "/"),
		task_output(0, 10, Stream::Stdout, "a"),
		task_output(0, 10, Stream::Stdout, "b"),
		task_output(0, 10, Stream::Stderr, "c"),
		task_output(0, 10, Stream::Stdout, "d"),
		task_output(0, 20, Stream::Stdout, "e"),
		task_finished(0, 20, 20, Some(ChildExit::Code(0))),
	]);
	let clock = clock();
	let mut child = replay.spawn(&program(&["build"]), None, &clock).unwrap();
	let chunk_list: Vec<ChildEvent> = served(&clock, child.as_mut())
		.await
		.into_iter()
		.map(|(_, event)| event)
		.collect();
	assert_eq!(
		chunk_list,
		[
			ChildEvent::Chunk(child_chunk(Stream::Stdout, &["a", "b"])),
			ChildEvent::Chunk(child_chunk(Stream::Stderr, &["c"])),
			ChildEvent::Chunk(child_chunk(Stream::Stdout, &["d"])),
			ChildEvent::Chunk(child_chunk(Stream::Stdout, &["e"])),
			exit(0),
		]
	);
}

#[tokio::test(start_paused = true)]
async fn replay_serves_recorded_partial() {
	let replay = replay(vec![
		task_started(0, 1000, &["build"], "/"),
		task_output(0, 1000, Stream::Stdout, "a"),
		task_partial(0, 1000, Stream::Stdout, "1/8"),
		task_partial(0, 1000, Stream::Stdout, "2/8"),
		task_output(0, 1000, Stream::Stdout, "b"),
		task_partial(0, 1100, Stream::Stderr, "3/8"),
		task_finished(0, 1200, 200, Some(ChildExit::Code(0))),
	]);
	let clock = clock();
	let mut child = replay.spawn(&program(&["build"]), None, &clock).unwrap();
	let joined = ChildChunk {
		stream: Stream::Stdout,
		line_list: vec![ChildLine::new("a")],
		partial: Some(ChildLine::new("1/8")),
	};
	assert_eq!(
		served(&clock, child.as_mut()).await,
		[
			(Duration::ZERO, ChildEvent::Chunk(joined)),
			(
				Duration::ZERO,
				ChildEvent::Chunk(partial_chunk(Stream::Stdout, "2/8"))
			),
			(
				Duration::ZERO,
				ChildEvent::Chunk(child_chunk(Stream::Stdout, &["b"]))
			),
			(
				millisecond(100),
				ChildEvent::Chunk(partial_chunk(Stream::Stderr, "3/8"))
			),
			(millisecond(200), exit(0)),
		]
	);
}

#[tokio::test(start_paused = true)]
async fn replay_takes_first_unconsumed_match() {
	let replay = replay(
		[
			exiting_task(0, &["git", "status"], "/", 0),
			exiting_task(1, &["git", "log"], "/", 5),
			exiting_task(2, &["git", "status"], "/other", 2),
			exiting_task(3, &["git", "status"], "/", 1),
		]
		.concat(),
	);
	let clock = clock();
	let status = program(&["git", "status"]);
	for code in [0_i32, 1_i32] {
		let mut child = replay.spawn(&status, None, &clock).unwrap();
		assert_eq!(child.next().await, Some(exit(code)));
	}
	assert_eq!(
		replay.unconsumed(),
		[vec!["git", "log"], vec!["git", "status"]]
	);
	assert_eq!(
		spawn_error(&replay, &status).kind,
		SpawnErrorKind::Unrecorded
	);
}

#[test]
fn unrecorded_spawn_is_an_error_naming_argv() {
	let replay = Replay::empty();
	let error = spawn_error(&replay, &program(&["git", "push"]));
	assert_eq!(error.kind, SpawnErrorKind::Unrecorded);
	assert_eq!(error.source.kind(), io::ErrorKind::NotFound);
	let run = paused_session(&replay, async |session| {
		session
			.run(label!("git"), None, program(&["git", "push", "--force"]))
			.await
	});
	assert_eq!(
		run.end.value,
		Err(ProcError::Unrecorded {
			argv: vec!["git".to_owned(), "push".to_owned(), "--force".to_owned()],
		})
	);
	assert_eq!(replay.unconsumed(), Vec::<Vec<String>>::new());
}

#[tokio::test(start_paused = true)]
async fn replay_matches_lossy_argv() {
	let replay = replay(exiting_task(0, &["cat", "a\u{fffd}b"], "/", 0).to_vec());
	let clock = clock();
	let lossy = Program::new("cat", "/").arg(OsString::from_vec(b"a\xffb".to_vec()));
	let mut child = replay.spawn(&lossy, None, &clock).unwrap();
	assert_eq!(child.next().await, Some(exit(0)));
}

#[test]
fn replay_cwd_matches_after_redaction() {
	let redaction = Redaction::new(
		Some(PathBuf::from("/home/test")),
		Some(PathBuf::from("/tmp/demo-1000/log")),
	);
	let replay = replay_redacted(
		exiting_task(0, &["ls", "<log>/run", "--home=~/x"], "~/dev", 0).to_vec(),
		redaction,
	);
	let live = Program::new("ls", "/home/test/dev")
		.arg("/tmp/demo-1000/log/run")
		.arg("--home=/home/test/x");
	let run = paused_session(&replay, async |session| {
		session.run(label!("ls"), None, live).await.unwrap()
	});
	assert_eq!(run.end.value.outcome, TaskOutcome::Passed);
	assert_eq!(replay.unconsumed(), Vec::<Vec<String>>::new());
}

#[test]
fn replay_accepts_a_cwd_missing_here() {
	Replay::empty()
		.check_directory(Path::new("/nonexistent/dev"))
		.unwrap();
}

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
		ignored(Event::Debug {
			level: Level::Debug,
			message: "demo".to_owned(),
			target: "proc".to_owned(),
		}),
		ignored(Event::Summary {
			failed: None,
			duration_ms: 0,
			outcome: TaskOutcome::Passed,
			passed: 1,
			total: 1,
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

fn build_record_list(runner: &dyn Runner) -> Vec<Record> {
	paused_session(runner, async |session| {
		session
			.run(label!("build"), None, program(&["build", "--all"]))
			.await
			.unwrap()
	})
	.record_list
}

#[test]
fn replay_reproduces_each_live_record() {
	let live_child = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a", "b"])
		.partial(millisecond(0), Stream::Stdout, "1/8")
		.partial(millisecond(0), Stream::Stdout, "2/8")
		.chunk(millisecond(100), Stream::Stderr, &["c"])
		.partial(millisecond(300), Stream::Stderr, "3/8")
		.chunk(millisecond(400), Stream::Stdout, &["d"])
		.exit(millisecond(500), Some(ChildExit::Code(3)));
	let live = build_record_list(&ScriptedRunner::default().child(&["build", "--all"], live_child));
	let tmp = tempfile::tempdir().unwrap();
	let replay =
		Replay::from_event_file(&event_file(tmp.path(), &live), Redaction::new(None, None))
			.unwrap();
	assert_eq!(build_record_list(&replay), live);
}

#[test]
fn replay_answers_from_a_log_recorded_by_session() {
	let live_child = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a", "b"])
		.chunk(millisecond(100), Stream::Stderr, &["c"])
		.exit(millisecond(200), Some(ChildExit::Code(3)));
	let live = paused_session(
		&ScriptedRunner::default().child(&["build", "--all"], live_child),
		async |session| {
			session
				.run(label!("build"), None, program(&["build", "--all"]))
				.await
				.unwrap()
		},
	);
	let tmp = tempfile::tempdir().unwrap();
	let event_file = write_event_file(tmp.path(), &live.event_text);
	let replay = Replay::from_event_file(&event_file, Redaction::new(None, None)).unwrap();
	assert_eq!(replay.unconsumed(), [vec!["build", "--all"]]);
	let replayed = paused_session(&replay, async |session| {
		session
			.run(label!("build"), None, program(&["build", "--all"]))
			.await
			.unwrap()
	});
	assert_eq!(replayed.end.value, live.end.value);
	assert_eq!(replayed.record_list, live.record_list);
	assert_eq!(replay.unconsumed(), Vec::<Vec<String>>::new());
}

#[test]
fn replay_other_schema_is_error() {
	let future_header = ui::encode(&run_started(SCHEMA))
		.replace(&format!("\"schema\":{SCHEMA}"), "\"schema\":99")
		.replace("\"argv\"", "\"command_line\"");
	let error = replay_error(&format!(
		"{future_header}\n{{\"seq\":1,\"event\":{{\"unknown\":{{}}}}}}\n"
	));
	assert_eq!(format!("{error:?}"), "Schema { found: 99, expected: 3 }");
}

#[test]
fn replay_of_an_unreadable_event_file_is_error() {
	let error = Replay::from_event_file(
		Path::new("/nonexistent/events.jsonl"),
		Redaction::new(None, None),
	)
	.err()
	.unwrap();
	assert!(
		matches!(&error, ReplayError::Read(source) if source.raw_os_error() == Some(2_i32)),
		"{error:?}"
	);
}

#[test]
fn replay_invalid_record_is_error_naming_line() {
	let header = ui::encode(&run_started(SCHEMA));
	let error = replay_error(&format!("{header}\n{{\n"));
	assert_eq!(format!("{error:?}"), "Decode { line: 2 }");
}

#[test]
fn replay_skips_a_truncated_last_line() {
	let complete = [
		run_started(SCHEMA),
		task_started(0, 0, &["build"], "/"),
		task_finished(0, 0, 0, Some(ChildExit::Code(0))),
	]
	.map(|record| format!("{}\n", ui::encode(&record)))
	.concat();
	let cut = ui::encode(&task_started(1, 0, &["late"], "/"));
	let tmp = tempfile::tempdir().unwrap();
	let half = cut.len().div_euclid(2);
	let event_file = write_event_file(
		tmp.path(),
		&format!("{complete}{}", cut.get(..half).unwrap()),
	);
	let replay = Replay::from_event_file(&event_file, Redaction::new(None, None)).unwrap();
	assert_eq!(replay.unconsumed(), [vec!["build"]]);
}

#[test]
fn replay_without_header_is_error() {
	let task = ui::encode(&task_started(0, 0, &["build"], "/"));
	for text in [format!("{task}\n"), String::new(), "{\n".to_owned()] {
		assert_eq!(format!("{:?}", replay_error(&text)), "Decode { line: 1 }");
	}
}
