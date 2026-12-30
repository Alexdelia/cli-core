use std::io;

use ui::{Notice, Prose, TaskId, prose, resource};

use super::Session;
use crate::launcher::launcher_help;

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

	pub fn log_failed(&self, error: io::Error) {
		self.journal.log_failed(self.clock.now(), error);
	}

	pub fn warn<N>(&self, task: Option<TaskId>, notice: N)
	where
		N: Into<Notice>,
	{
		self.journal.warn(self.clock.now(), task, notice);
	}

	pub(in crate::session) fn warn_group_only(&self) {
		if !self.group_only_told.replace(true) {
			self.warn_with_help(
				None,
				prose!(
					"no {} of util-linux on PATH, a stopped command may leave processes behind",
					resource::command(&["setsid"])
				),
				launcher_help(),
			);
		}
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
