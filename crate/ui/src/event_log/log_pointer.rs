use std::path::Path;

use jiff::Timestamp;

use super::log_error::LogError;
use super::recorder::Recorder;
use crate::event::{Event, TaskId};
use crate::resource::{Label, path};

pub(super) fn record_log_pointer(
	recorder: &mut Recorder<'_>,
	at: Timestamp,
	task: Option<TaskId>,
	label: &Label,
) -> Result<(), LogError> {
	let logged = recorder.state().logged_path(label).map(Path::to_path_buf);
	logged.map_or(Ok(()), |log| {
		recorder.emit_at(at, task, Event::Info(vec![path::log(&log)]))
	})
}
