#[cfg(feature = "report")]
mod report;

use std::fmt::{self, Debug, Formatter};
use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;

use super::ask_record::{ask_confirm, ask_pick};
#[cfg(any(test, feature = "test-util"))]
use super::event_opener::EventOpener;
use super::event_opener::create_event_file;
use super::log_pointer::record_log_pointer;
use super::recorder::Recorder;
use super::run_close::{close, finish_running};
use super::run_lock::RunLock;
use super::run_opening::{RunOpening, record_start};
use super::run_tally::RunTally;
use super::{LogError, ResizeListener, RunHeaderInput, TaskEnd, TaskStart};
use crate::ask::AskError;
use crate::console::{Mode, Stdio};
use crate::event::{ChildLine, Event, Notice, Stream, TaskId, TaskOutcome, TerminalSize};
use crate::fragment::Fragment;
use crate::level::Level;
use crate::resource::Label;
#[cfg(any(test, feature = "test-util"))]
use crate::run_dir::DEFAULT_RETENTION;

pub struct EventLog<'stdio> {
	_lock: RunLock,
	closed: bool,
	mode: Mode,
	opened_at: Timestamp,
	recorder: Recorder<'stdio>,
	#[cfg(feature = "report")]
	report_config: Option<crate::ReportConfig>,
	tally: RunTally,
}

impl<'stdio> EventLog<'stdio> {
	pub fn check_size(&mut self, at: Timestamp) -> Result<(), LogError> {
		self.recorder.advance(at);
		self.recorder.check_size()
	}

	fn close_at(
		&mut self,
		at: Timestamp,
		forced: bool,
		duration: Duration,
	) -> Result<TaskOutcome, LogError> {
		self.recorder.advance(at);
		self.closed = true;
		close(&mut self.recorder, &mut self.tally, forced, duration)
	}

	pub fn confirm(
		&mut self,
		at: Timestamp,
		question: &[Fragment],
		interrupted: &dyn Fn() -> bool,
	) -> Result<Result<bool, AskError>, LogError> {
		self.recorder.advance(at);
		ask_confirm(&mut self.recorder, self.mode, question, interrupted)
	}

	pub fn debug(
		&mut self,
		at: Timestamp,
		level: Level,
		target: String,
		message: String,
	) -> Result<(), LogError> {
		let debug = Event::Debug {
			level,
			message,
			target,
		};
		self.recorder.emit_at(at, None, debug)
	}

	pub fn draw(&mut self, byte_list: &[u8]) -> Result<(), LogError> {
		self.recorder.draw(byte_list)
	}

	pub fn error<N>(
		&mut self,
		at: Timestamp,
		task: Option<TaskId>,
		notice: N,
	) -> Result<(), LogError>
	where
		N: Into<Notice>,
	{
		self.recorder.emit_at(at, task, Event::Error(notice.into()))
	}

	pub fn finish(mut self, at: Timestamp, duration: Duration) -> Result<TaskOutcome, LogError> {
		self.close_at(at, false, duration)
	}

	pub fn finish_failed(
		mut self,
		at: Timestamp,
		duration: Duration,
	) -> Result<TaskOutcome, LogError> {
		self.close_at(at, true, duration)
	}

	pub fn finish_task(&mut self, at: Timestamp, id: TaskId, end: TaskEnd) -> Result<(), LogError> {
		self.recorder.advance(at);
		if !self.tally.stop(id) {
			return Ok(());
		}
		finish_running(&mut self.recorder, &mut self.tally, id, end)
	}

	pub fn flush(&mut self) -> Result<(), LogError> {
		self.recorder.flush()
	}

	pub fn hand_over(&mut self, at: Timestamp) -> Result<(), LogError> {
		self.recorder.advance(at);
		self.recorder.hand_over()
	}

	pub fn hold_live(&mut self, at: Timestamp) -> Result<(), LogError> {
		self.recorder.advance(at);
		self.recorder.hold_live()
	}

	pub fn info(
		&mut self,
		at: Timestamp,
		task: Option<TaskId>,
		fragment_list: Vec<Fragment>,
	) -> Result<(), LogError> {
		self.recorder.emit_at(at, task, Event::Info(fragment_list))
	}

	#[must_use]
	pub const fn is_broken(&self) -> bool {
		self.recorder.is_broken()
	}

	#[must_use]
	pub fn log_path(&self, task: TaskId) -> Option<&Path> {
		self.recorder.state().written_log_path(task)
	}

	pub fn log_pointer(
		&mut self,
		at: Timestamp,
		task: Option<TaskId>,
		label: &Label,
	) -> Result<(), LogError> {
		record_log_pointer(&mut self.recorder, at, task, label)
	}

	pub fn on_resize(&mut self, listener: ResizeListener) {
		self.recorder.listen(listener);
	}

	pub fn open(
		stdio: &'stdio mut Stdio,
		root: &Path,
		header: RunHeaderInput,
		mode: Mode,
		at: Timestamp,
		retention: Duration,
	) -> Result<Self, LogError> {
		let opening = RunOpening::local(at, retention, &create_event_file);
		Self::open_as(stdio, root, header, mode, opening)
	}

	pub(super) fn open_as(
		stdio: &'stdio mut Stdio,
		root: &Path,
		header: RunHeaderInput,
		mode: Mode,
		opening: RunOpening<'_>,
	) -> Result<Self, LogError> {
		let (recorder, lock, unswept) = opening.open_plain(stdio, root, &header, mode)?;
		let mut log = Self {
			_lock: lock,
			closed: false,
			mode,
			opened_at: recorder.last_at(),
			recorder,
			#[cfg(feature = "report")]
			report_config: None,
			tally: RunTally::default(),
		};
		record_start(&mut log.recorder, header, unswept.then_some(root))?;
		Ok(log)
	}

	#[cfg(any(test, feature = "test-util"))]
	pub fn open_with(
		stdio: &'stdio mut Stdio,
		root: &Path,
		header: RunHeaderInput,
		mode: Mode,
		at: Timestamp,
		event_opener: &EventOpener,
	) -> Result<Self, LogError> {
		let opening = RunOpening::local(at, DEFAULT_RETENTION, event_opener);
		Self::open_as(stdio, root, header, mode, opening)
	}

	pub fn output(
		&mut self,
		at: Timestamp,
		id: TaskId,
		stream: Stream,
		line: ChildLine,
	) -> Result<(), LogError> {
		self.recorder
			.emit_at(at, Some(id), Event::TaskOutput { line, stream })
	}

	pub fn partial(
		&mut self,
		at: Timestamp,
		id: TaskId,
		stream: Stream,
		line: ChildLine,
	) -> Result<(), LogError> {
		self.recorder
			.emit_at(at, Some(id), Event::TaskPartial { line, stream })
	}

	pub fn pick(
		&mut self,
		at: Timestamp,
		item_list: &[Fragment],
		interrupted: &dyn Fn() -> bool,
	) -> Result<Result<Option<usize>, AskError>, LogError> {
		self.recorder.advance(at);
		ask_pick(&mut self.recorder, self.mode, item_list, interrupted)
	}

	pub fn release_live(&mut self, at: Timestamp) -> Result<(), LogError> {
		self.recorder.advance(at);
		self.recorder.release_live()
	}

	#[must_use]
	pub fn run_dir(&self) -> &Path {
		self.recorder.run_dir()
	}

	#[must_use]
	pub const fn size(&self) -> Option<TerminalSize> {
		self.recorder.size()
	}

	pub fn task(&mut self, at: Timestamp, id: TaskId, start: TaskStart) -> Result<(), LogError> {
		self.recorder.advance(at);
		self.tally.start(id, self.recorder.last_at());
		self.recorder.emit(Some(id), start.into_event())
	}

	pub fn tick(&mut self, at: Timestamp, task: Option<TaskId>) -> Result<(), LogError> {
		self.recorder.emit_at(at, task, Event::Tick)
	}

	pub fn warn<N>(
		&mut self,
		at: Timestamp,
		task: Option<TaskId>,
		notice: N,
	) -> Result<(), LogError>
	where
		N: Into<Notice>,
	{
		self.recorder.emit_at(at, task, Event::Warn(notice.into()))
	}
}

impl Debug for EventLog<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("EventLog")
			.field("run_dir", &self.run_dir())
			.finish_non_exhaustive()
	}
}

impl Drop for EventLog<'_> {
	fn drop(&mut self) {
		if !self.closed {
			let duration = self.recorder.since(self.opened_at);
			let _closed = close(&mut self.recorder, &mut self.tally, true, duration);
		}
		self.recorder.abandon_if_broken();
		let _flushed = self.recorder.flush();
	}
}
