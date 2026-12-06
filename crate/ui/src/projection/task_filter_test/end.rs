use jiff::Timestamp;

use super::filtered::{filter, shown};
use crate::event::{ChildExit, FollowEnd, Record, TaskOutcome};
use crate::label;
use crate::test_support::script;

fn ended(record_list: &[Record]) -> FollowEnd {
	let (mut filter, end) = filter(Timestamp::UNIX_EPOCH);
	let _shown = shown(&mut filter, record_list);
	end.read()
}

#[test]
fn no_finished_task_is_gone() {
	let end = ended(&[
		script::started(1, "build-api-cargo"),
		script::started(2, "build-api-clean"),
		script::finished(2, TaskOutcome::Skipped, 1),
	]);
	assert_eq!(end, FollowEnd::Gone);
}

#[test]
fn passing_teardown_keeps_the_cargo_failure() {
	let end = ended(&[
		script::started(1, "build-api-cargo"),
		script::exited(1, TaskOutcome::Failed, 1, ChildExit::Code(101)),
		script::started(2, "build-api-docker"),
		script::exited(2, TaskOutcome::Passed, 1, ChildExit::Code(0)),
		script::started(3, "fetch"),
		script::exited(3, TaskOutcome::Failed, 1, ChildExit::Code(1)),
	]);
	assert_eq!(
		end,
		FollowEnd::Failed {
			code: 101_i32,
			task: label!("build-api-cargo"),
		}
	);
}

#[test]
fn failing_teardown_after_a_passed_build_is_a_failure() {
	let end = ended(&[
		script::started(1, "build-api-cargo"),
		script::exited(1, TaskOutcome::Passed, 1, ChildExit::Code(0)),
		script::started(2, "build-api-docker"),
		script::exited(2, TaskOutcome::Failed, 1, ChildExit::Code(1)),
	]);
	assert_eq!(
		end,
		FollowEnd::Failed {
			code: 1_i32,
			task: label!("build-api-docker"),
		}
	);
}

#[test]
fn an_interrupted_task_outranks_a_pass() {
	let end = ended(&[
		script::started(1, "build-api-cargo"),
		script::exited(1, TaskOutcome::Failed, 1, ChildExit::Signal(2)),
		script::started(2, "build-api-docker"),
		script::exited(2, TaskOutcome::Passed, 1, ChildExit::Code(0)),
	]);
	assert_eq!(end, FollowEnd::Interrupted);
}
