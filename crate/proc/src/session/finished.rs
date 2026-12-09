use ui::{ChildExit, TaskId, TaskOutcome};

use crate::runner::SpawnErrorKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finished {
	pub end: End,
	pub id: TaskId,
	pub outcome: TaskOutcome,
	pub stderr: Vec<u8>,
	pub stdout: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
	Exited(Option<ChildExit>),
	SpawnFailed(SpawnErrorKind),
}
