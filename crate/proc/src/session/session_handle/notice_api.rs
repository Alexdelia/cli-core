use ui::{Notice, Prose, TaskId};

use super::Session;

impl Session<'_> {
	pub fn error<N>(&self, task: Option<TaskId>, notice: N)
	where
		N: Into<Notice>,
	{
		self.journal.error(self.clock.now(), task, notice);
	}

	pub fn error_with_help(&self, task: Option<TaskId>, prose: Prose, help: Prose) {
		self.error(
			task,
			Notice {
				prose,
				help: Some(help),
			},
		);
	}

	pub fn warn<N>(&self, task: Option<TaskId>, notice: N)
	where
		N: Into<Notice>,
	{
		self.journal.warn(self.clock.now(), task, notice);
	}

	pub fn warn_with_help(&self, task: Option<TaskId>, prose: Prose, help: Prose) {
		self.warn(
			task,
			Notice {
				prose,
				help: Some(help),
			},
		);
	}
}
