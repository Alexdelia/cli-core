use std::io;
use std::time::Duration;

use clock::SystemClock;
use jiff::Timestamp;
use ui::ChildExit;

use super::scripted_runner::ScriptedRunner;
use crate::program::Program;
use crate::runner::{ChildEvent, Runner as _, SpawnError, SpawnErrorKind};
use crate::test_support::scripted_child::ScriptedChild;

fn exiting(code: i32) -> ScriptedChild {
	ScriptedChild::default().exit(Duration::ZERO, Some(ChildExit::Code(code)))
}

#[tokio::test(start_paused = true)]
async fn scripted_runner_serves_each_script_once_in_order() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let runner = ScriptedRunner::default()
		.child(&["git", "status"], exiting(0))
		.child(&["git", "status"], exiting(1));
	let program = Program::new("git", "/repo").arg("status");
	for code in [0_i32, 1_i32] {
		let mut child = runner.spawn(&program, None, &clock).unwrap();
		assert_eq!(
			child.next().await,
			Some(ChildEvent::Exited(Some(ChildExit::Code(code))))
		);
	}
	let error = runner.spawn(&program, None, &clock).err().unwrap();
	assert_eq!(error.kind, SpawnErrorKind::Unrecorded);
	assert_eq!(runner.spawn_list(), vec![vec!["git", "status"]; 3]);
}

#[test]
fn scripted_runner_returns_a_scripted_failure() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let runner = ScriptedRunner::default().failure(
		&["missing"],
		SpawnError {
			kind: SpawnErrorKind::NotFound,
			source: io::Error::from(io::ErrorKind::NotFound),
		},
	);
	let error = runner
		.spawn(&Program::new("missing", "/"), None, &clock)
		.err()
		.unwrap();
	assert_eq!(error.kind, SpawnErrorKind::NotFound);
}

#[test]
fn scripted_runner_debug_hides_its_scripts() {
	assert_eq!(
		format!("{:?}", ScriptedRunner::default()),
		"ScriptedRunner { .. }"
	);
}
