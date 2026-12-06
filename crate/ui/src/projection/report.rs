use super::{Append, Frame, Projection, RunState};
use crate::event::{Event, Record};
use crate::styled_line::StyledLine;

#[derive(Debug)]
pub struct Report {
	final_line: Append,
}

impl Report {
	#[must_use]
	pub const fn over(final_line: Append) -> Self {
		Self { final_line }
	}
}

impl Projection for Report {
	fn apply(&mut self, state: &RunState, record: &Record, line: Option<&StyledLine>) -> Frame {
		let frame = self.final_line.apply(state, record, line);
		if matches!(record.event, Event::Info(_)) {
			Frame::default()
		} else {
			frame
		}
	}
}
