use super::Replay;
use crate::error::ProcError;
use crate::program::Program;
use crate::redaction::Redaction;
use crate::runner::{ChildChunk, ChildEvent, Runner as _, SpawnErrorKind};
use crate::test_support::argv_program::program;
use crate::test_support::child_chunk::{child_chunk, partial_chunk};
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::paused_session;
use crate::test_support::replay_record::{
	clock, exit, replay, replay_redacted, served, spawn_error,
};
use crate::test_support::task_record::{task_finished, task_output, task_partial, task_started};
use clock::Clock as _;
use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::OsStringExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;
use ui::{ChildExit, ChildLine, Record, Stream, TaskOutcome, label};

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
