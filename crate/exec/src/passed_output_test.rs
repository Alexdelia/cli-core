use app::Exit;
use proc::{End, Finished, SpawnErrorKind};
use ui::{ChildExit, TaskId, TaskOutcome};

use crate::passed_output::passed_output;

fn finished(end: End, outcome: TaskOutcome) -> Finished {
	Finished {
		end,
		id: TaskId(0),
		outcome,
		stderr: Vec::new(),
		stdout: b"out\n".to_vec(),
	}
}

#[test]
fn passed_task_gives_its_stdout() {
	let passed = finished(End::Exited(Some(ChildExit::Code(0))), TaskOutcome::Passed);
	assert_eq!(passed_output(&passed), Ok(b"out\n".to_vec()));
}

#[test]
fn failed_task_gives_its_exit() {
	let failed = finished(End::Exited(Some(ChildExit::Code(4))), TaskOutcome::Failed);
	assert_eq!(passed_output(&failed), Err(Exit::Code(4)));
}

#[test]
fn unspawned_task_gives_the_shell_code() {
	let unspawned = finished(
		End::SpawnFailed(SpawnErrorKind::NotFound),
		TaskOutcome::Failed,
	);
	assert_eq!(passed_output(&unspawned), Err(Exit::Code(127)));
}
