use super::block::{LineShapes, ReportLine};
use super::state::{Change, ReportState};
use crate::console::Mode;
use crate::event::{Record, Stream};
use crate::layout::LineShape;
use crate::projection::{Frame, Projection, RunState, Sink};
use crate::report::{ReportConfig, ReportStream};
use crate::serializer::{Plain, Serializer};
use crate::styled_line::StyledLine;

pub(crate) struct ReportAppend {
	diagnostic_shape: LineShape,
	serializer: Box<dyn Serializer>,
	shape: LineShape,
	show_debug: bool,
	state: ReportState,
	stderr_serializer: Option<Box<dyn Serializer>>,
	target: Sink,
}

impl ReportAppend {
	pub(crate) fn new(mode: Mode, show_debug: bool, config: ReportConfig) -> Self {
		let (diagnostic_shape, stderr_serializer) = match config.stream {
			ReportStream::Split => (mode.stderr_shape, Some(mode.serializer(Stream::Stderr))),
			ReportStream::Stdout => (LineShape::Log, None),
		};
		Self {
			diagnostic_shape,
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

	pub(crate) fn run_log(mode: Mode, config: ReportConfig) -> Self {
		Self {
			diagnostic_shape: LineShape::Log,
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
			Change::None | Change::Redraw | Change::Refresh | Change::Tick => Frame::default(),
		}
	}
}
