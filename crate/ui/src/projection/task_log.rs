use super::{Frame, Projection, RunState, Sink};
use crate::core_theme::THEME;
use crate::event::Record;
use crate::serializer::{Plain, Serializer as _};
use crate::styled_line::StyledLine;

#[derive(Clone, Copy, Debug)]
pub struct TaskLog;

impl Projection for TaskLog {
	fn apply(&mut self, _state: &RunState, record: &Record, line: Option<&StyledLine>) -> Frame {
		match (line, record.task) {
			(Some(shown), Some(id)) => Frame(vec![(
				Sink::TaskLog(id),
				format!("{}\n", Plain::new(&THEME).line(shown)),
			)]),
			_ => Frame::default(),
		}
	}
}
