use super::block::{LineShapes, ReportLine};
use super::state::{Change, ReportState};
use crate::console::Mode;
use crate::event::{Record, Stream};
use crate::layout::LineShape;
use crate::projection::{Frame, Projection, RunState, Sink};
use crate::report::ReportConfig;
use crate::serializer::{Plain, Serializer};
use crate::styled_line::StyledLine;

pub(crate) struct ReportAppend {
	diagnostic_shape: LineShape,
	serializer: Box<dyn Serializer>,
	shape: LineShape,
	show_debug: bool,
	split_stderr: bool,
	state: ReportState,
	stderr_serializer: Option<Box<dyn Serializer>>,
	target: Sink,
}

impl ReportAppend {
	pub(crate) fn new(mode: Mode, show_debug: bool, config: ReportConfig) -> Self {
		Self {
			diagnostic_shape: mode.stderr_shape,
			serializer: mode.serializer(Stream::Stdout),
			shape: LineShape::Log,
			show_debug,
			split_stderr: true,
			state: ReportState::new(config),
			stderr_serializer: Some(mode.serializer(Stream::Stderr)),
			target: Sink::Stdout,
		}
	}

	fn render(&self, entry: ReportLine) -> (Sink, String) {
		let sink = if entry.diagnostic && self.split_stderr {
			Sink::Stderr
		} else {
			self.target
		};
		let line = if sink.console_stream().is_some() {
			entry.line
		} else {
			entry.line.redacted()
		};
		let serializer = if sink == Sink::Stderr {
			self.stderr_serializer
				.as_deref()
				.unwrap_or_else(|| self.serializer.as_ref())
		} else {
			self.serializer.as_ref()
		};
		(sink, format!("{}\n", serializer.line(&line)))
	}

	pub(crate) fn run_log(mode: Mode, config: ReportConfig) -> Self {
		Self {
			diagnostic_shape: LineShape::Log,
			serializer: Box::new(Plain::new(mode.theme)),
			shape: LineShape::Log,
			show_debug: false,
			split_stderr: false,
			state: ReportState::new(config),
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
		match self
			.state
			.process(record, state, self.shapes(), self.show_debug)
		{
			Change::Permanent(line_list) => Frame(
				line_list
					.into_iter()
					.map(|entry| self.render(entry))
					.collect(),
			),
			Change::None | Change::Redraw | Change::Tick => Frame::default(),
		}
	}
}
