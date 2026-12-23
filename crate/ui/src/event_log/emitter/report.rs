use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;

use super::EventLog;
use crate::console::{Mode, Stdio};
use crate::event::{Event, ReportRowId};
use crate::event_log::RunHeaderInput;
use crate::event_log::event_opener::create_event_file;
use crate::event_log::log_error::LogError;
use crate::event_log::run_opening::{RunOpening, record_start};
use crate::event_log::run_tally::RunTally;
use crate::report::{ReportConfig, ReportDetailBlock, ReportOutcome, ReportProgress};
use crate::resource::Label;

impl EventLog<'_> {
	pub fn open_report<'stdio>(
		stdio: &'stdio mut Stdio,
		root: &Path,
		mut header: RunHeaderInput,
		mode: Mode,
		at: Timestamp,
		retention: Duration,
		config: ReportConfig,
	) -> Result<EventLog<'stdio>, LogError> {
		header.report_mode = true;
		let opening = RunOpening::local(at, retention, &create_event_file);
		let (recorder, lock, unswept) = opening.open(stdio, root, &header, mode, Some(config))?;
		let mut log = EventLog {
			_lock: lock,
			closed: false,
			mode,
			opened_at: recorder.last_at(),
			recorder,
			report_config: Some(config),
			tally: RunTally::report(),
		};
		record_start(&mut log.recorder, header, unswept.then_some(root))?;
		Ok(log)
	}

	#[must_use]
	pub const fn report_config(&self) -> Option<ReportConfig> {
		self.report_config
	}

	pub fn report_detail(
		&mut self,
		at: Timestamp,
		id: ReportRowId,
		block: ReportDetailBlock,
	) -> Result<(), LogError> {
		self.recorder
			.emit_at(at, Some(id.0), Event::ReportDetail { block })
	}

	pub fn report_finished(
		&mut self,
		at: Timestamp,
		id: ReportRowId,
		outcome: ReportOutcome,
		duration: Duration,
	) -> Result<(), LogError> {
		self.recorder.advance(at);
		self.tally.report_finished(id, outcome);
		let duration_ms = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
		self.recorder.emit(
			Some(id.0),
			Event::ReportRowFinished {
				duration_ms,
				outcome,
			},
		)
	}

	pub fn report_log_pointer(
		&mut self,
		at: Timestamp,
		id: ReportRowId,
		path: &Path,
	) -> Result<(), LogError> {
		let path_string = path.to_string_lossy().into_owned();
		self.recorder.emit_at(
			at,
			Some(id.0),
			Event::ReportLogPointer { path: path_string },
		)
	}

	pub fn report_progress(
		&mut self,
		at: Timestamp,
		id: ReportRowId,
		progress: ReportProgress,
	) -> Result<(), LogError> {
		self.recorder
			.emit_at(at, Some(id.0), Event::ReportProgress { progress })
	}

	pub fn report_started(
		&mut self,
		at: Timestamp,
		id: ReportRowId,
		label: Label,
	) -> Result<(), LogError> {
		self.recorder.advance(at);
		self.tally.report_started(id, self.recorder.last_at());
		self.recorder
			.emit(Some(id.0), Event::ReportRowStarted { label })
	}

	pub fn report_waiting(
		&mut self,
		at: Timestamp,
		id: ReportRowId,
		label: Label,
	) -> Result<(), LogError> {
		self.recorder.advance(at);
		self.tally.report_waiting(id);
		self.recorder
			.emit(Some(id.0), Event::ReportRowWaiting { label })
	}

	pub fn settle_live(&mut self) -> Result<(), LogError> {
		self.recorder.settle_live()
	}
}
