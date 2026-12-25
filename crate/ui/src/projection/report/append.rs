use super::block::{LineShapes, ReportLine};
use super::heartbeat::Heartbeat;
use super::state::{Change, ReportState};
use crate::console::Mode;
use crate::event::{Record, Stream};
use crate::layout::{self, LineShape};
use crate::projection::{Frame, Projection, RunState, Sink};
use crate::report::{ReportConfig, ReportStream};
use crate::serializer::{Plain, Serializer};
use crate::styled_line::StyledLine;

pub(crate) struct ReportAppend {
	diagnostic_shape: LineShape,
	heartbeat: Heartbeat,
	serializer: Box<dyn Serializer>,
	shape: LineShape,
	show_debug: bool,
	state: ReportState,
	stderr_serializer: Option<Box<dyn Serializer>>,
	target: Sink,
}

impl ReportAppend {
	fn beat(&mut self) -> Vec<ReportLine> {
		let at = self.state.latest_at;
		if !self.heartbeat.is_due(at) {
			return Vec::new();
		}
		let Some(row) = self.state.first_running() else {
			return Vec::new();
		};
		self.heartbeat.beat(at);
		vec![ReportLine::cut(layout::report_running(
			row.label(),
			row.elapsed(at),
			self.shape,
		))]
	}

	fn changed(&mut self, state: &RunState, record: &Record) -> Vec<ReportLine> {
		let shapes = self.shapes();
		let change = self.state.process(record, state, shapes, self.show_debug);
		self.heartbeat.open(self.state.latest_at);
		match change {
			Change::Permanent(line_list) => {
				self.heartbeat.printed(self.state.latest_at);
				line_list
			}
			Change::Tick => self.beat(),
			Change::None | Change::Redraw | Change::Refresh => Vec::new(),
		}
	}

	pub(crate) fn new(mode: Mode, show_debug: bool, config: ReportConfig) -> Self {
		let (diagnostic_shape, stderr_serializer) = match config.stream {
			ReportStream::Split => (mode.stderr_shape, Some(mode.serializer(Stream::Stderr))),
			ReportStream::Silent | ReportStream::Stdout => (LineShape::Log, None),
		};
		Self {
			diagnostic_shape,
			heartbeat: Heartbeat::new(config.heartbeat),
			serializer: mode.serializer(Stream::Stdout),
			shape: LineShape::Log,
			show_debug,
			state: ReportState::new(config),
			stderr_serializer,
			target: Sink::Stdout,
		}
	}

	fn render(&self, entry: ReportLine) -> (Sink, String) {
		let (sink, serializer) = match self.stderr_serializer.as_deref() {
			Some(stderr) if entry.diagnostic => (Sink::Stderr, stderr),
			Some(_) | None => (self.target, self.serializer.as_ref()),
		};
		let line = if sink.console_stream().is_some() {
			entry.line
		} else {
			entry.line.redacted()
		};
		(sink, format!("{text}\n", text = serializer.line(&line)))
	}

	pub(crate) fn replayed(self) -> Self {
		Self {
			heartbeat: self.heartbeat.replayed(),
			..self
		}
	}

	pub(crate) fn run_log(mode: Mode, config: ReportConfig) -> Self {
		Self {
			diagnostic_shape: LineShape::Log,
			heartbeat: Heartbeat::new(None),
			serializer: Box::new(Plain::new(mode.theme)),
			shape: LineShape::Log,
			show_debug: false,
			state: ReportState::new(config.complete()),
			stderr_serializer: None,
			target: Sink::RunLog,
		}
	}

	const fn shapes(&self) -> LineShapes {
		LineShapes {
			diagnostic: self.diagnostic_shape,
			main: self.shape,
		}
	}
}

impl Projection for ReportAppend {
	fn apply(&mut self, state: &RunState, record: &Record, _line: Option<&StyledLine>) -> Frame {
		let line_list = self.changed(state, record);
		Frame(
			line_list
				.into_iter()
				.map(|entry| self.render(entry))
				.collect(),
		)
	}

	fn hold_live(&mut self) -> Frame {
		self.heartbeat.hold();
		Frame::default()
	}

	fn release_live(&mut self, _state: &RunState) -> Frame {
		self.heartbeat.release(self.state.latest_at);
		Frame::default()
	}

	fn settle_live(&mut self, _state: &RunState) -> Frame {
		self.heartbeat.catch_up();
		Frame::default()
	}
}
