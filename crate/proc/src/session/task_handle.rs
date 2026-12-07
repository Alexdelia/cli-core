use std::fmt::{self, Debug, Formatter};
use std::time::Duration;

use clock::Clock;
use ui::resource::Command;
use ui::{Label, TaskEnd, TaskId, TaskOutcome, TaskStart};

use super::hold::Hold;
use crate::error::ProcError;
use crate::journal::Journal;

#[must_use]
pub struct TaskHandle<'session> {
	_running: Hold<'session>,
	clock: &'session dyn Clock,
	id: TaskId,
	journal: &'session Journal,
	started: Duration,
}

impl Debug for TaskHandle<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("TaskHandle")
			.field("id", &self.id)
			.finish_non_exhaustive()
	}
}

impl<'session> TaskHandle<'session> {
	#[must_use]
	pub fn finish(self, outcome: TaskOutcome) -> TaskId {
		let end = TaskEnd {
			outcome,
			duration: self.clock.elapsed().saturating_sub(self.started),
			exit: None,
		};
		self.journal.finish_task(self.clock.now(), self.id, end);
		self.id
	}

	#[must_use]
	pub const fn id(&self) -> TaskId {
		self.id
	}

	pub(super) fn start(
		journal: &'session Journal,
		clock: &'session dyn Clock,
		running: Hold<'session>,
		label: Label,
		command: Option<Command>,
	) -> Result<Self, ProcError> {
		let start = TaskStart {
			label,
			command,
			invocation: None,
		};
		journal.start(clock.now(), start).map(|id| Self {
			journal,
			clock,
			id,
			started: clock.elapsed(),
			_running: running,
		})
	}
}
