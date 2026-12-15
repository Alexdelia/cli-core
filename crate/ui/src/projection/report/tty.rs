use jiff::Timestamp;

use super::block::{LineShapes, ReportLine};
use super::live::live_line_list;
use super::state::{Change, ReportState};
use crate::console::Mode;
use crate::event::Record;
use crate::layout::LineShape;
use crate::projection::fit::Fit;
use crate::projection::tty::fit_line::fit_line;
use crate::projection::{Frame, Projection, RunState, Sink};
use crate::report::ReportConfig;
use crate::serializer::{Ansi, Serializer as _};
use crate::styled_line::StyledLine;
use crate::terminal_escape::{AUTOWRAP_OFF, AUTOWRAP_ON, LINE_END, erase_live_region};
use crate::throttle::Throttle;

pub(crate) struct ReportTty {
	held: usize,
	live_height: usize,
	serializer: Ansi,
	show_debug: bool,
	state: ReportState,
	throttle: Throttle,
}

impl ReportTty {
	fn draw(&mut self, state: &RunState, permanent_list: &[ReportLine]) -> String {
		let col_count = state.size().map(|size| usize::from(size.cols));
		let live_list = if self.held == 0 {
			live_line_list(&self.state, state, &self.serializer)
		} else {
			Vec::new()
		};
		let mut text = erase_live_region(self.live_height);
		for entry in permanent_list {
			let serialized = match entry.fit {
				Fit::Cut => fit_line(&self.serializer, &entry.line, col_count),
				Fit::Whole => self.serializer.line(&entry.line),
			};
			text.push_str(&serialized);
			text.push_str(LINE_END);
		}
		if !live_list.is_empty() {
			text.push_str(AUTOWRAP_OFF);
			text.push_str(&live_list.join(LINE_END));
			text.push_str(AUTOWRAP_ON);
		}
		self.live_height = live_list.len();
		text
	}

	pub(crate) fn new(mode: Mode, show_debug: bool, config: ReportConfig) -> Self {
		Self {
			held: 0,
			live_height: 0,
			serializer: Ansi::new(mode.theme, mode.glyph, mode.color.stdout),
			show_debug,
			state: ReportState::new(config),
			throttle: Throttle::default(),
		}
	}

	fn redraw(&mut self, state: &RunState, at: Timestamp, permanent_list: &[ReportLine]) -> String {
		let text = self.draw(state, permanent_list);
		self.throttle.mark(at);
		text
	}
}

impl Projection for ReportTty {
	fn abandon(&mut self) -> Frame {
		if self.live_height == 0 {
			return Frame::default();
		}
		self.live_height = 0;
		Frame(vec![(Sink::Stdout, LINE_END.to_owned())])
	}

	fn apply(&mut self, state: &RunState, record: &Record, _line: Option<&StyledLine>) -> Frame {
		let text = match self.state.process(record, state, shapes(), self.show_debug) {
			Change::None => String::new(),
			Change::Permanent(line_list) => self.redraw(state, record.at, &line_list),
			Change::Redraw => self.redraw(state, record.at, &[]),
			Change::Tick => {
				if (!self.state.row_map.is_empty() || !self.state.trace_map.is_empty())
					&& self.throttle.due(record.at)
				{
					self.redraw(state, record.at, &[])
				} else {
					String::new()
				}
			}
		};
		stdout_frame(text)
	}

	fn erase_live(&mut self) -> Frame {
		if self.live_height == 0 {
			return Frame::default();
		}
		let text = erase_live_region(self.live_height);
		self.live_height = 0;
		Frame(vec![(Sink::Stdout, text)])
	}

	fn hold_live(&mut self) -> Frame {
		self.held = self.held.saturating_add(1);
		self.erase_live()
	}

	fn redraw_live(&mut self, state: &RunState) -> Frame {
		if self.live_height == 0 {
			return Frame::default();
		}
		stdout_frame(self.draw(state, &[]))
	}

	fn release_live(&mut self, state: &RunState) -> Frame {
		self.held = self.held.saturating_sub(1);
		stdout_frame(self.draw(state, &[]))
	}
}

const fn shapes() -> LineShapes {
	LineShapes {
		diagnostic: LineShape::Terminal,
		main: LineShape::Terminal,
	}
}

fn stdout_frame(text: String) -> Frame {
	if text.is_empty() {
		Frame::default()
	} else {
		Frame(vec![(Sink::Stdout, text)])
	}
}
