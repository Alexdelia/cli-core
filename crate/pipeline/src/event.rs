use std::io;

use crate::{Grant, TaskId, WorkEnd};

pub(crate) enum Event {
	Ended(TaskId, WorkEnd),
	Granted(TaskId, io::Result<Grant>),
}
