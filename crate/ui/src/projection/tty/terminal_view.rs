use jiff::Timestamp;

use super::fit_line::fit_line;
use super::live_region::live_line_list;
use crate::event::{Event, Record};
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::projection::final_line::FinalLine;
use crate::projection::final_line_list::final_line_list;
use crate::projection::fit::Fit;
use crate::projection::{Frame, Projection, RunState, Sink};
use crate::serializer::{Ansi, Serializer as _};
use crate::styled_line::StyledLine;
use crate::terminal_escape::{AUTOWRAP_OFF, AUTOWRAP_ON, LINE_END, erase_live_region};
use crate::theme::Theme;
use crate::throttle::Throttle;

#[derive(Clone, Copy, Debug)]
pub struct Tty {
	held: usize,
	live_height: usize,
	serializer: Ansi,
	show_debug: bool,
	throttle: Throttle,
}

impl Tty {
	fn draw(&mut self, state: &RunState, permanent_list: &[FinalLine]) -> String {
		let col_count = state.size().map(|size| usize::from(size.cols));
		let live_list = if self.held == 0 {
			live_line_list(state, &self.serializer)
		} else {
			Vec::new()
		};
		let mut text = erase_live_region(self.live_height);
		for final_line in permanent_list {
			let serialized = match final_line.fit() {
				Fit::Cut => fit_line(&self.serializer, final_line.line(), col_count),
				Fit::Whole => self.serializer.line(final_line.line()),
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

	fn live(&mut self, state: &RunState, at: Timestamp, live_changed: bool) -> String {
		if live_changed && self.throttle.due(at) {
			self.redraw(state, at, &[])
		} else {
			String::new()
		}
	}

	#[must_use]
	pub fn new(theme: &'static Theme, glyph: GlyphMode, color: bool) -> Self {
		Self {
			held: 0,
			live_height: 0,
			serializer: Ansi::new(theme, glyph, color),
			show_debug: false,
			throttle: Throttle::default(),
		}
	}

	fn redraw(&mut self, state: &RunState, at: Timestamp, permanent_list: &[FinalLine]) -> String {
		let text = self.draw(state, permanent_list);
		self.throttle.mark(at);
		text
	}

	#[must_use]
	pub const fn showing_debug(self, show_debug: bool) -> Self {
		Self { show_debug, ..self }
	}

	fn structural(&mut self, state: &RunState, record: &Record) -> String {
		let permanent_list = final_line_list(
			state,
			record,
			LineShape::Terminal,
			LineShape::Terminal,
			self.show_debug,
		);
		self.redraw(state, record.at, &permanent_list)
	}
}

impl Projection for Tty {
	fn abandon(&mut self) -> Frame {
		if self.live_height == 0 {
			return Frame::default();
		}
		self.live_height = 0;
		Frame(vec![(Sink::Stdout, LINE_END.to_owned())])
	}

	fn apply(&mut self, state: &RunState, record: &Record, line: Option<&StyledLine>) -> Frame {
		let text = match (record.event.clone(), self.show_debug) {
			(
				Event::Debug {
					level: _level,
					message: _message,
					target: _target,
				},
				false,
			) => String::new(),
			(
				Event::TaskOutput {
					line: _child_line,
					stream: _stream,
				},
				_,
			) => self.live(state, record.at, line.is_some()),
			(
				Event::TaskPartial {
					line: _child_line,
					stream: _stream,
				},
				_,
			) => {
				let shown = record.task.is_some_and(|id| state.shows_partial(id));
				self.live(state, record.at, shown)
			}
			(Event::Tick, _) => {
				let running = !state.running_list().is_empty();
				self.live(state, record.at, running)
			}
			_ => self.structural(state, record),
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

fn stdout_frame(text: String) -> Frame {
	if text.is_empty() {
		Frame::default()
	} else {
		Frame(vec![(Sink::Stdout, text)])
	}
}
