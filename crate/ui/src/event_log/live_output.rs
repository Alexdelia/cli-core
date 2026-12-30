use std::io;
use std::path::Path;

use super::sink_writer::SinkWriter;
use crate::console::{Mode, Stdio};
use crate::event::{Event, Record, TaskId, TerminalSize};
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
	pub(super) fn apply(&mut self, record: &Record) -> io::Result<()> {
		if let Some(id) = finished_task(record) {
			self.settle_log(id);
		}
		let mut result = Ok(());
		for (sink, text) in self.projector.apply(record) {
			let written = self.write(sink, &text);
			result = result.and(written);
		}
		result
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
		let flushed = self.sink.flush();
		for id in self.sink.lost_task_list() {
			self.projector.lose_log(id);
		}
		flushed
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

	fn note_loss(&mut self, id: TaskId) {
		if self.sink.has_lost(Sink::TaskLog(id)) {
			self.projector.lose_log(id);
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

	fn settle_log(&mut self, id: TaskId) {
		self.sink.flush_log(Sink::TaskLog(id));
		self.note_loss(id);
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

	pub(super) const fn take_file_failure(&mut self) -> Option<io::Error> {
		self.sink.take_file_failure()
	}

	fn write(&mut self, sink: Sink, text: &str) -> io::Result<()> {
		let written = self.sink.write(sink, text, self.projector.state());
		if let Some(id) = sink.task() {
			self.note_loss(id);
		}
		written
	}

	fn write_frame(&mut self, frame: Vec<(Sink, String)>) -> io::Result<()> {
		frame
			.into_iter()
			.try_for_each(|(sink, text)| self.write(sink, &text))
	}
}

const fn finished_task(record: &Record) -> Option<TaskId> {
	let Event::TaskFinished {
		duration_ms: _duration_ms,
		exit: _exit,
		outcome: _outcome,
	} = record.event
	else {
		return None;
	};
	record.task
}
