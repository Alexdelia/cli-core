use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::{SignedDuration, Timestamp};

use super::followed::{SLICE, STEP, followed, opening};
use crate::core_theme::THEME;
use crate::event::{ChildExit, FollowEnd, TaskOutcome};
use crate::label;
use crate::layout::LineShape;
use crate::projection::{Append, Sink};
use crate::serializer::Plain;
use crate::test_support::live_run::LiveRun;
use crate::test_support::run_input::START;
use crate::test_support::script;
use crate::test_support::solo::Solo;

fn lock_taken() -> Timestamp {
	Timestamp::UNIX_EPOCH
		.checked_add(SignedDuration::from_secs(5))
		.unwrap()
}

#[tokio::test(start_paused = true)]
async fn follow_task_shows_only_that_group() {
	let run = LiveRun::start(&opening());
	let clock = SystemClock::at(START);
	let write = async {
		clock.sleep(STEP).await;
		run.append_record_list(&[
			script::warn("careful"),
			script::exited(1, TaskOutcome::Passed, 340, ChildExit::Code(0)),
			script::output(2, "broken"),
			script::finished(2, TaskOutcome::Failed, 5),
			script::started(3, "lint"),
			script::finished(3, TaskOutcome::Passed, 7),
			script::summary(TaskOutcome::Failed, 3, 4, 400),
		]);
	};
	let ((end, out, err), ()) = tokio::join!(
		followed(run.path(), Timestamp::UNIX_EPOCH, &clock, &|| false),
		write
	);
	assert_eq!(end.unwrap(), FollowEnd::Passed);
	assert_eq!(out, "OK build-api-cargo 340ms\n");
	assert_eq!(err, "");
	let elapsed = clock.elapsed();
	assert!(elapsed >= STEP, "{elapsed:?}");
	assert!(elapsed <= STEP.saturating_add(SLICE), "{elapsed:?}");
}

#[tokio::test(start_paused = true)]
async fn follow_task_skips_a_task_started_before_the_lock() {
	let before = 1_000;
	let after = 9_000;
	let mut run = LiveRun::start(&[
		script::run_started(None),
		script::timed(before, script::started(1, "build-api-cargo")),
		script::timed(
			before,
			script::exited(1, TaskOutcome::Failed, 1, ChildExit::Code(101)),
		),
		script::timed(after, script::started(2, "build-api-cargo")),
		script::timed(after, script::finished(2, TaskOutcome::Passed, 20)),
	]);
	run.end();
	let clock = SystemClock::at(START);
	let (end, out, _err) = followed(run.path(), lock_taken(), &clock, &|| false).await;
	assert_eq!(end.unwrap(), FollowEnd::Passed);
	assert_eq!(out, "OK build-api-cargo 20ms\n");
	assert_eq!(clock.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn follow_task_stops_when_released() {
	let run = LiveRun::start(&opening());
	let clock = SystemClock::at(START);
	let released = AtomicBool::new(false);
	let write = async {
		clock.sleep(STEP).await;
		run.append_record_list(&[script::exited(
			1,
			TaskOutcome::Passed,
			340,
			ChildExit::Code(0),
		)]);
		released.store(true, Ordering::Relaxed);
	};
	let is_released = || released.load(Ordering::Relaxed);
	let ((end, out, _err), ()) = tokio::join!(
		followed(run.path(), Timestamp::UNIX_EPOCH, &clock, &is_released),
		write
	);
	assert_eq!(end.unwrap(), FollowEnd::Passed);
	assert_eq!(out, "OK build-api-cargo 340ms\n");
	let elapsed = clock.elapsed();
	assert!(elapsed >= STEP, "{elapsed:?}");
	assert!(elapsed <= STEP.saturating_add(SLICE), "{elapsed:?}");
}

#[tokio::test(start_paused = true)]
async fn follow_task_returns_the_failure() {
	let mut run = LiveRun::start(&opening());
	run.append_record_list(&[
		script::output(1, "error[E0425]"),
		script::exited(1, TaskOutcome::Failed, 900, ChildExit::Code(101)),
	]);
	run.end();
	let clock = SystemClock::at(START);
	let (end, out, _err) = followed(run.path(), Timestamp::UNIX_EPOCH, &clock, &|| false).await;
	assert_eq!(
		end.unwrap(),
		FollowEnd::Failed {
			code: 101_i32,
			task: label!("build-api-cargo"),
		}
	);
	assert_eq!(
		out,
		format!(
			"build-api-cargo $\nbuild-api-cargo | compiling\nbuild-api-cargo | error[E0425]\nbuild-api-cargo = {}/build-api-cargo.log\nKO build-api-cargo 900ms\n",
			run.path().display()
		)
	);
}

#[tokio::test(start_paused = true)]
async fn follow_task_of_a_gone_writer_is_gone() {
	let mut run = LiveRun::start(&opening());
	run.end();
	let clock = SystemClock::at(START);
	let (end, out, _err) = followed(run.path(), Timestamp::UNIX_EPOCH, &clock, &|| false).await;
	assert_eq!(end.unwrap(), FollowEnd::Gone);
	assert_eq!(out, "");
}

#[tokio::test(start_paused = true)]
async fn follow_task_of_a_missing_run_is_read_error() {
	let tmp = tempfile::tempdir().unwrap();
	let clock = SystemClock::at(START);
	let (end, _out, _err) = followed(tmp.path(), Timestamp::UNIX_EPOCH, &clock, &|| false).await;
	assert!(
		end.unwrap_err()
			.to_string()
			.starts_with("cannot read the event log "),
	);
}

#[tokio::test(start_paused = true)]
async fn follow_task_keeps_the_leader_log_name_of_a_skipped_task() {
	let mut run = LiveRun::start(&[
		script::run_started(None),
		script::started(1, "build-api-cargo"),
		script::exited(1, TaskOutcome::Passed, 1, ChildExit::Code(0)),
		script::timed(9_000, script::started(2, "build-api-cargo")),
		script::timed(9_000, script::output(2, "broken")),
		script::timed(
			9_000,
			script::exited(2, TaskOutcome::Failed, 20, ChildExit::Code(101)),
		),
	]);
	run.end();
	let clock = SystemClock::at(START);
	let (_end, out, _err) = followed(run.path(), lock_taken(), &clock, &|| false).await;
	assert_eq!(
		out,
		format!(
			"build-api-cargo $\nbuild-api-cargo | broken\nbuild-api-cargo = {}/build-api-cargo-2.log\nKO build-api-cargo 20ms\n",
			run.path().display()
		)
	);
}

#[tokio::test(start_paused = true)]
async fn follow_task_off_terminal_uses_append() {
	let group_list = [
		script::run_started(None),
		script::started(1, "build-api-cargo"),
		script::output(1, "compiling"),
		script::output(1, "error[E0425]"),
		script::exited(1, TaskOutcome::Failed, 900, ChildExit::Code(101)),
	];
	let mut record_list = group_list.to_vec();
	record_list.insert(2, script::started(2, "lint"));
	record_list.insert(3, script::output(2, "linting"));
	record_list.push(script::warn("careful"));
	record_list.push(script::finished(2, TaskOutcome::Failed, 5));
	let mut run = LiveRun::start(&record_list);
	run.end();
	let mut run_log = Solo::in_dir(
		Append::new(
			Box::new(Plain::new(&THEME)),
			false,
			Sink::RunLog,
			LineShape::Log,
		),
		run.path(),
	);
	let expected: String = group_list
		.iter()
		.flat_map(|record| run_log.apply(record).0)
		.map(|(_, text)| text)
		.collect();
	let clock = SystemClock::at(START);
	let (end, out, err) = followed(run.path(), Timestamp::UNIX_EPOCH, &clock, &|| false).await;
	assert_eq!(
		end.unwrap(),
		FollowEnd::Failed {
			code: 101_i32,
			task: label!("build-api-cargo"),
		}
	);
	assert_eq!(out, expected);
	assert!(
		out.starts_with("build-api-cargo $\nbuild-api-cargo | compiling\n"),
		"{out}"
	);
	assert_eq!(err, "");
}
