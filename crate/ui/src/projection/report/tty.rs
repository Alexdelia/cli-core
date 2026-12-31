use std::mem;

use jiff::Timestamp;

use super::block::{LineShapes, ReportLine};
use super::live::live_line_list;
use super::state::{Change, ReportState};
use crate::console::Mode;
use crate::event::{Event, Record, ReportRowId};
use crate::layout::LineShape;
use crate::projection::fit::Fit;
use crate::projection::fit_line;
use crate::projection::{Frame, Projection, RunState, Sink};
use crate::report::ReportConfig;
use crate::serializer::{Ansi, Serializer as _};
use crate::styled_line::StyledLine;
use crate::terminal_escape::{
	AUTOWRAP_OFF, AUTOWRAP_ON, EMPTY_SCREEN, LINE_END, erase_live_region,
};
use crate::throttle::Throttle;

pub(crate) struct ReportTty {
	clears_screen: bool,
	drawn_sequence: u64,
	held: usize,
	live_height: usize,
	serializer: Ansi,
	show_debug: bool,
	stale: bool,
	start_throttle: Throttle,
	state: ReportState,
	throttle: Throttle,
}

impl ReportTty {
	fn changed(&mut self, state: &RunState, record: &Record) -> String {
		match self.state.process(record, state, shapes(), self.show_debug) {
			Change::Permanent(line_list) => self.redraw(state, record.at, &line_list),
			Change::Redraw => self.redraw(state, record.at, &[]),
			Change::Refresh => {
				self.stale = true;
				self.refresh(state, record.at)
			}
			Change::Tick if self.is_live() => self.refresh(state, record.at),
			Change::None | Change::Tick => String::new(),
		}
	}

	fn claims_waiting_frame(&mut self, record: &Record) -> bool {
		let undrawn = matches!(&record.event, Event::ReportRowStarted { label: _label })
			&& self.start_throttle.due(record.at)
			&& record
				.task
				.and_then(|id| self.state.row_map.get(&ReportRowId(id)))
				.is_some_and(|row| row.sequence() >= self.drawn_sequence);
		if undrawn {
			self.start_throttle.mark(record.at);
		}
		undrawn
	}

	fn draw(&mut self, state: &RunState, permanent_list: &[ReportLine]) -> String {
		let col_count = state.size().map(|size| usize::from(size.cols));
		let live_list = if self.held == 0 {
			live_line_list(&self.state, state, &self.serializer)
		} else {
			Vec::new()
		};
		let mut text = self.emptied(!permanent_list.is_empty());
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
		self.stale = false;
		self.drawn_sequence = self.state.next_sequence;
		text
	}

	fn emptied(&mut self, is_permanent: bool) -> String {
		if is_permanent && mem::take(&mut self.clears_screen) {
			EMPTY_SCREEN.to_owned()
		} else {
			erase_live_region(self.live_height)
		}
	}

	const fn finishes_shown_row(&self, record: &Record) -> bool {
		if let Event::ReportRowFinished {
			duration_ms: _duration_ms,
			outcome,
		} = record.event
		{
			return self.state.config.shown.shows(outcome);
		}
		false
	}

	fn is_live(&self) -> bool {
		self.stale || !self.state.row_map.is_empty() || !self.state.trace_map.is_empty()
	}

	fn last_live_state(&mut self, state: &RunState, record: &Record) -> String {
		if self.stale && (self.finishes_shown_row(record) || self.claims_waiting_frame(record)) {
			self.draw(state, &[])
		} else {
			String::new()
		}
	}

	pub(crate) fn new(mode: Mode, show_debug: bool, config: ReportConfig) -> Self {
		Self {
			clears_screen: config.clear_screen,
			drawn_sequence: 0,
			held: 0,
			live_height: 0,
			serializer: Ansi::new(mode.theme, mode.glyph, mode.color.stdout),
			show_debug,
			stale: false,
			start_throttle: Throttle::default(),
			state: ReportState::new(config),
			throttle: Throttle::default(),
		}
	}

	fn redraw(&mut self, state: &RunState, at: Timestamp, permanent_list: &[ReportLine]) -> String {
		let text = self.draw(state, permanent_list);
		self.throttle.mark(at);
		text
	}

	fn refresh(&mut self, state: &RunState, at: Timestamp) -> String {
		if self.throttle.due(at) {
			self.redraw(state, at, &[])
		} else {
			String::new()
		}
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
		let last_live_state = self.last_live_state(state, record);
		let changed = self.changed(state, record);
		stdout_frame([last_live_state, changed].concat())
	}

	fn end_live(&mut self) -> Frame {
		self.erase_live()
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

	fn settle_live(&mut self, state: &RunState) -> Frame {
		if !self.stale {
			return Frame::default();
		}
		let latest_at = self.state.latest_at;
		stdout_frame(self.redraw(state, latest_at, &[]))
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
