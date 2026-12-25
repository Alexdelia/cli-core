use std::io;
use std::path::Path;

use super::sink_writer::SinkWriter;
use crate::console::{Mode, Stdio};
use crate::event::{Record, TerminalSize};
use crate::layout::LineShape;
use crate::projection::{Append, Projector, RunState, Sink, TaskLog, mode_projection};
#[cfg(feature = "report")]
use crate::projection::{report_projection, report_run_log};
#[cfg(feature = "report")]
use crate::report::{ReportConfig, ReportStream};
use crate::serializer::Plain;

pub(super) struct LiveOutput<'stdio> {
	projector: Projector,
	sink: SinkWriter<'stdio>,
}

impl<'stdio> LiveOutput<'stdio> {
	pub(super) fn abandon(&mut self) -> io::Result<()> {
		let frame = self.projector.abandon();
		self.write_each(frame)
	}

	pub(super) fn apply(&mut self, record: &Record) -> io::Result<()> {
		let frame = self.projector.apply(record);
		self.write_each(frame)
	}

	pub(super) fn can_ask(&self) -> bool {
		self.sink.can_ask()
	}

	pub(super) fn draw(&mut self, byte_list: &[u8]) -> io::Result<()> {
		self.sink.draw(byte_list)
	}

	pub(super) fn erase_live(&mut self) -> io::Result<()> {
		let frame = self.projector.erase_live();
		self.write_frame(frame)
	}

	pub(super) fn flush(&mut self) -> io::Result<()> {
		self.sink.flush()
	}

	pub(super) fn hold_live(&mut self) -> io::Result<()> {
		let frame = self.projector.hold_live();
		let erased = self.write_frame(frame);
		self.sink.hold_console();
		erased
	}

	pub(super) fn new(stdio: &'stdio mut Stdio, run_dir: &Path, mode: Mode) -> Self {
		let run_log = Append::new(
			Box::new(Plain::new(mode.theme)),
			false,
			Sink::RunLog,
			LineShape::Log,
		);
		Self {
			projector: Projector::new(
				run_dir.to_path_buf(),
				vec![
					mode_projection(mode, false),
					Box::new(run_log),
					Box::new(TaskLog),
				],
			),
			sink: SinkWriter::new(stdio, run_dir),
		}
	}

	#[cfg(feature = "report")]
	pub(super) fn new_report(
		stdio: &'stdio mut Stdio,
		run_dir: &Path,
		mode: Mode,
		config: ReportConfig,
	) -> Self {
		let run_log = report_run_log(mode, config);
		let sink = SinkWriter::new(stdio, run_dir).surviving_closed_pipe();
		Self {
			projector: Projector::new(
				run_dir.to_path_buf(),
				vec![
					report_projection(mode, false, config),
					run_log,
					Box::new(TaskLog),
				],
			),
			sink: if config.stream == ReportStream::Silent {
				sink.silenced()
			} else {
				sink
			},
		}
	}

	pub(super) fn release_live(&mut self) -> (io::Result<()>, usize) {
		let frame = self.projector.release_live();
		let restored = self.sink.restore_terminal();
		let released = self.sink.release_console();
		let dropped_line_count = self.sink.take_dropped_line_count();
		let shown = restored
			.and(released)
			.and_then(|()| self.write_frame(frame));
		(shown, dropped_line_count)
	}

	#[cfg(feature = "report")]
	pub(super) fn settle_live(&mut self) -> io::Result<()> {
		let frame = self.projector.settle_live();
		self.write_frame(frame)
	}

	pub(super) fn size(&self) -> Option<TerminalSize> {
		self.sink.size()
	}

	pub(super) const fn state(&self) -> &RunState {
		self.projector.state()
	}

	pub(super) const fn stdio(&mut self) -> &mut Stdio {
		self.sink.stdio()
	}

	fn write_each(&mut self, frame: Vec<(Sink, String)>) -> io::Result<()> {
		let mut result = Ok(());
		for (sink, text) in frame {
			let written = self.sink.write(sink, &text, self.projector.state());
			result = result.and(written);
		}
		result
	}

	fn write_frame(&mut self, frame: Vec<(Sink, String)>) -> io::Result<()> {
		frame
			.into_iter()
			.try_for_each(|(sink, text)| self.sink.write(sink, &text, self.projector.state()))
	}
}
