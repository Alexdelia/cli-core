use std::fmt::{self, Debug, Formatter};

use super::channel::Channel;
use super::final_line_list::final_line_list;
use super::{Frame, Projection, RunState, Sink};
use crate::event::Record;
use crate::layout::LineShape;
use crate::serializer::Serializer;
use crate::styled_line::StyledLine;

pub struct Append {
	diagnostic_shape: LineShape,
	serializer: Box<dyn Serializer>,
	shape: LineShape,
	show_debug: bool,
	split_stderr: bool,
	stderr_serializer: Option<Box<dyn Serializer>>,
	target: Sink,
}

impl Append {
	#[must_use]
	pub fn new(
		serializer: Box<dyn Serializer>,
		split_stderr: bool,
		target: Sink,
		shape: LineShape,
	) -> Self {
		Self {
			diagnostic_shape: shape,
			serializer,
			shape,
			show_debug: false,
			split_stderr,
			stderr_serializer: None,
			target,
		}
	}

	fn serializer_for(&self, sink: Sink) -> &dyn Serializer {
		self.stderr_serializer
			.as_deref()
			.filter(|_| sink == Sink::Stderr)
			.unwrap_or_else(|| self.serializer.as_ref())
	}

	#[must_use]
	pub fn showing_debug(self, show_debug: bool) -> Self {
		Self { show_debug, ..self }
	}

	const fn sink(&self, channel: Channel) -> Sink {
		match channel {
			Channel::Diagnostic if self.split_stderr => Sink::Stderr,
			Channel::Diagnostic | Channel::Main => self.target,
		}
	}

	#[must_use]
	pub fn split(
		stdout: Box<dyn Serializer>,
		stderr: Box<dyn Serializer>,
		stdout_shape: LineShape,
		stderr_shape: LineShape,
	) -> Self {
		Self {
			diagnostic_shape: stderr_shape,
			serializer: stdout,
			shape: stdout_shape,
			show_debug: false,
			split_stderr: true,
			stderr_serializer: Some(stderr),
			target: Sink::Stdout,
		}
	}
}

impl Debug for Append {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("Append")
			.field("diagnostic_shape", &self.diagnostic_shape)
			.field("shape", &self.shape)
			.field("show_debug", &self.show_debug)
			.field("split_stderr", &self.split_stderr)
			.field("target", &self.target)
			.finish_non_exhaustive()
	}
}

impl Projection for Append {
	fn apply(&mut self, state: &RunState, record: &Record, _line: Option<&StyledLine>) -> Frame {
		let final_list = final_line_list(
			state,
			record,
			self.shape,
			self.diagnostic_shape,
			self.show_debug,
		);
		Frame(
			final_list
				.into_iter()
				.map(|final_line| {
					let sink = self.sink(final_line.channel());
					let shown = final_line.into_line();
					let line = if sink.console_stream().is_some() {
						shown
					} else {
						shown.redacted()
					};
					let text = self.serializer_for(sink).line(&line);
					(sink, format!("{text}\n"))
				})
				.collect(),
		)
	}
}
