use crate::event::{Stream, TaskId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sink {
	RunLog,
	Stderr,
	Stdout,
	TaskLog(TaskId),
}

impl Sink {
	pub(crate) const fn console_stream(self) -> Option<Stream> {
		match self {
			Self::RunLog | Self::TaskLog(_) => None,
			Self::Stderr => Some(Stream::Stderr),
			Self::Stdout => Some(Stream::Stdout),
		}
	}

	pub(crate) const fn task(self) -> Option<TaskId> {
		match self {
			Self::RunLog | Self::Stderr | Self::Stdout => None,
			Self::TaskLog(id) => Some(id),
		}
	}
}
