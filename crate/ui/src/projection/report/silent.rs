use crate::event::Record;
use crate::projection::{Frame, Projection, RunState};
use crate::styled_line::StyledLine;

pub(crate) struct ReportSilent;

impl Projection for ReportSilent {
	fn apply(&mut self, _state: &RunState, _record: &Record, _line: Option<&StyledLine>) -> Frame {
		Frame::default()
	}
}
