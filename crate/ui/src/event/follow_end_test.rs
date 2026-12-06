use super::follow_end::FollowEnd;
use crate::event::{ChildExit, TaskOutcome};
use crate::label;

#[test]
fn only_an_exit_code_is_a_failure() {
	assert_eq!(
		FollowEnd::of(
			TaskOutcome::Failed,
			Some(ChildExit::Code(101)),
			&label!("build-api-cargo")
		),
		Some(FollowEnd::Failed {
			code: 101_i32,
			task: label!("build-api-cargo"),
		})
	);
	assert_eq!(
		FollowEnd::of(
			TaskOutcome::Failed,
			Some(ChildExit::Signal(2)),
			&label!("build-api-cargo")
		),
		Some(FollowEnd::Interrupted)
	);
	assert_eq!(
		FollowEnd::of(TaskOutcome::Failed, None, &label!("build-api-cargo")),
		Some(FollowEnd::Gone)
	);
}

#[test]
fn a_pass_is_a_pass_unless_signalled() {
	assert_eq!(
		FollowEnd::of(
			TaskOutcome::Passed,
			Some(ChildExit::Code(0)),
			&label!("build-api-cargo")
		),
		Some(FollowEnd::Passed)
	);
	assert_eq!(
		FollowEnd::of(TaskOutcome::Passed, None, &label!("build-api-cargo")),
		Some(FollowEnd::Passed)
	);
	assert_eq!(
		FollowEnd::of(
			TaskOutcome::Passed,
			Some(ChildExit::Signal(15)),
			&label!("build-api-cargo")
		),
		Some(FollowEnd::Interrupted)
	);
}

fn cargo_failed() -> FollowEnd {
	FollowEnd::Failed {
		code: 101_i32,
		task: label!("build-api-cargo"),
	}
}

#[test]
fn the_worst_end_sticks() {
	let order = [
		FollowEnd::Passed,
		FollowEnd::Gone,
		FollowEnd::Interrupted,
		cargo_failed(),
	];
	for (index, better) in order.iter().enumerate() {
		for worse in &order[index..] {
			assert_eq!(better.clone().worse(worse.clone()), *worse);
			assert_eq!(worse.clone().worse(better.clone()), *worse);
		}
	}
}

#[test]
fn an_unread_end_weighs_like_a_gone_one() {
	assert_eq!(FollowEnd::Gone.worse(FollowEnd::Unread), FollowEnd::Gone);
	assert_eq!(FollowEnd::Unread.worse(FollowEnd::Gone), FollowEnd::Unread);
	assert_eq!(
		FollowEnd::Passed.worse(FollowEnd::Unread),
		FollowEnd::Unread
	);
	assert_eq!(
		FollowEnd::Unread.worse(FollowEnd::Interrupted),
		FollowEnd::Interrupted
	);
}

#[test]
fn the_first_failure_is_kept() {
	let teardown_failed = FollowEnd::Failed {
		code: 1_i32,
		task: label!("build-api-docker"),
	};
	assert_eq!(cargo_failed().worse(teardown_failed), cargo_failed());
}

#[test]
fn a_skipped_task_ends_nothing() {
	assert_eq!(
		FollowEnd::of(TaskOutcome::Skipped, None, &label!("build-api-cargo")),
		None
	);
	assert_eq!(
		FollowEnd::of(
			TaskOutcome::Skipped,
			Some(ChildExit::Signal(2)),
			&label!("build-api-cargo")
		),
		None
	);
}
