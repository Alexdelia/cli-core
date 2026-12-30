use std::io;
use std::path::Path;

use jiff::Timestamp;

use super::EventLog;
use crate::event::TaskId;
use crate::event_log::log_error::LogError;
use crate::event_log::log_pointer::record_log_pointer;
use crate::resource::Label;

impl EventLog<'_> {
	pub fn log_failed(&mut self, at: Timestamp, error: &io::Error) -> Result<(), LogError> {
		self.recorder.advance(at);
		self.recorder.lose_log(error)
	}

	#[must_use]
	pub fn log_path(&self, task: TaskId) -> Option<&Path> {
		self.recorder.state().written_log_path(task)
	}

	pub fn log_pointer(
		&mut self,
		at: Timestamp,
		task: Option<TaskId>,
		label: &Label,
	) -> Result<(), LogError> {
		record_log_pointer(&mut self.recorder, at, task, label)
	}
}
