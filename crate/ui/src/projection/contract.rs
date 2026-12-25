use super::{Frame, RunState};
use crate::event::{Record, TerminalSize};
use crate::styled_line::StyledLine;

pub trait Projection: Send {
	fn abandon(&mut self) -> Frame {
		Frame::default()
	}

	fn apply(&mut self, state: &RunState, record: &Record, line: Option<&StyledLine>) -> Frame;

	fn end_live(&mut self) -> Frame {
		Frame::default()
	}

	fn erase_live(&mut self) -> Frame {
		Frame::default()
	}

	fn hold_live(&mut self) -> Frame {
		Frame::default()
	}

	fn redraw_live(&mut self, _state: &RunState) -> Frame {
		Frame::default()
	}

	fn release_live(&mut self, _state: &RunState) -> Frame {
		Frame::default()
	}

	fn resize(&mut self, _size: Option<TerminalSize>) -> Frame {
		Frame::default()
	}

	fn settle_live(&mut self, _state: &RunState) -> Frame {
		Frame::default()
	}
}
