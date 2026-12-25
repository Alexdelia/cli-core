use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;

use super::event_writer::EventWriter;
use super::live_output::LiveOutput;
use super::log_error::LogError;
use super::resize_listener::ResizeListener;
use super::size_watch::SizeWatch;
use crate::console::{Mode, Stdio};
use crate::event::{Event, Notice, TaskId, TerminalSize};
use crate::projection::RunState;
#[cfg(feature = "report")]
use crate::report::ReportConfig;
use crate::{prose, resource};

pub(super) struct Recorder<'stdio> {
	event_writer: EventWriter,
	last_at: Timestamp,
	output: LiveOutput<'stdio>,
	run_dir: PathBuf,
	size_watch: SizeWatch,
}

impl<'stdio> Recorder<'stdio> {
	pub(super) fn abandon_if_broken(&mut self) {
		if self.event_writer.is_broken() {
			let _abandoned = self.output.abandon();
		}
	}

	pub(super) fn advance(&mut self, at: Timestamp) {
		self.last_at = self.last_at.max(at);
	}

	pub(super) fn can_ask(&self) -> bool {
		self.output.can_ask()
	}

	pub(super) fn check_size(&mut self) -> Result<(), LogError> {
		let polled = self
			.size_watch
			.mark(self.last_at)
			.then(|| self.output.size())
			.flatten();
		self.resize_to(polled)
	}

	pub(super) fn draw(&mut self, byte_list: &[u8]) -> Result<(), LogError> {
		self.output.draw(byte_list).map_err(LogError::sink)
	}

	pub(super) fn emit(&mut self, task: Option<TaskId>, event: Event) -> Result<(), LogError> {
		let polled = self
			.size_watch
			.due(self.last_at)
			.then(|| self.output.size())
			.flatten();
		self.resize_to(polled)?;
		self.record(task, event)
	}

	pub(super) fn emit_at(
		&mut self,
		at: Timestamp,
		task: Option<TaskId>,
		event: Event,
	) -> Result<(), LogError> {
		self.advance(at);
		self.emit(task, event)
	}

	pub(super) fn flush(&mut self) -> Result<(), LogError> {
		let event_flush = self.event_writer.flush();
		let sink = self.output.flush().map_err(LogError::sink);
		event_flush.and(sink)
	}

	pub(super) fn hand_over(&mut self) -> Result<(), LogError> {
		self.output
			.erase_live()
			.map_err(LogError::sink)
			.and_then(|()| self.flush())?;
		Ok(())
	}

	pub(super) fn hold_live(&mut self) -> Result<(), LogError> {
		self.output.hold_live().map_err(LogError::sink)
	}

	pub(super) const fn is_broken(&self) -> bool {
		self.event_writer.is_broken()
	}

	pub(super) const fn last_at(&self) -> Timestamp {
		self.last_at
	}

	pub(super) fn listen(&mut self, listener: ResizeListener) {
		self.size_watch.listen(listener);
	}

	pub(super) fn new(
		stdio: &'stdio mut Stdio,
		run_dir: PathBuf,
		event_writer: EventWriter,
		mode: Mode,
		window: Option<TerminalSize>,
		at: Timestamp,
		#[cfg(feature = "report")] report_config: Option<ReportConfig>,
	) -> Self {
		#[cfg(feature = "report")]
		let output = match report_config {
			Some(config) => LiveOutput::new_report(stdio, &run_dir, mode, config),
			None => LiveOutput::new(stdio, &run_dir, mode),
		};
		#[cfg(not(feature = "report"))]
		let output = LiveOutput::new(stdio, &run_dir, mode);
		Self {
			event_writer,
			last_at: at,
			output,
			run_dir,
			size_watch: SizeWatch::new(window, at),
		}
	}

	pub(super) fn record(&mut self, task: Option<TaskId>, event: Event) -> Result<(), LogError> {
		let record = self.event_writer.append(task, self.last_at, event)?;
		self.output.apply(&record).map_err(LogError::sink)
	}

	pub(super) fn release_live(&mut self) -> Result<(), LogError> {
		let (shown, dropped_line_count) = self.output.release_live();
		let warned = self.warn_dropped(dropped_line_count);
		shown.map_err(LogError::sink).and(warned)
	}

	fn resize_to(&mut self, polled: Option<TerminalSize>) -> Result<(), LogError> {
		self.size_watch
			.changed(polled)
			.map_or(Ok(()), |size| self.record(None, Event::Resized(size)))
	}

	pub(super) fn run_dir(&self) -> &Path {
		&self.run_dir
	}

	#[cfg(feature = "report")]
	pub(super) fn settle_live(&mut self) -> Result<(), LogError> {
		self.output.settle_live().map_err(LogError::sink)
	}

	pub(super) fn since(&self, start: Timestamp) -> Duration {
		Duration::try_from(self.last_at.duration_since(start)).unwrap_or_default()
	}

	pub(super) const fn size(&self) -> Option<TerminalSize> {
		self.size_watch.size()
	}

	pub(super) const fn state(&self) -> &RunState {
		self.output.state()
	}

	pub(super) const fn stdio(&mut self) -> &mut Stdio {
		self.output.stdio()
	}

	fn warn_dropped(&mut self, dropped_line_count: usize) -> Result<(), LogError> {
		if dropped_line_count == 0 {
			return Ok(());
		}
		let count = resource::number(u64::try_from(dropped_line_count).unwrap_or(u64::MAX));
		let warning = prose!("{} lines dropped while the terminal was handed over", count);
		self.emit(None, Event::Warn(Notice::from(warning)))
	}
}
