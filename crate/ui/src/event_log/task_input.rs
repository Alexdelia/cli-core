use std::time::Duration;

use crate::event::{ChildExit, Event, Invocation, TaskOutcome, TransformId};
use crate::resource::{Command, Label};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskStart {
	pub command: Option<Command>,
	pub invocation: Option<Invocation>,
	pub label: Label,
}

impl TaskStart {
	pub(super) fn into_event(self) -> Event {
		Event::TaskStarted {
			command: self.command,
			invocation: self.invocation,
			label: self.label,
			transform: vec![TransformId::Default],
		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskEnd {
	pub duration: Duration,
	pub exit: Option<ChildExit>,
	pub outcome: TaskOutcome,
}
