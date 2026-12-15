use std::fs;
use std::path::Path;
use std::time::Duration;

use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use super::event_opener::EventOpener;
use super::event_writer::EventWriter;
use super::header_input::RunHeaderInput;
use super::log_error::LogError;
use super::recorder::Recorder;
use super::run_lock::RunLock;
use crate::console::{Mode, Stdio};
use crate::event::{Event, Notice, TerminalSize};
use crate::prose;
#[cfg(feature = "report")]
use crate::report::ReportConfig;
use crate::resource::path;
use crate::run_dir::{CreateError, RunId, create, point_latest, sweep};

const SIZELESS_LIVE_SIZE: TerminalSize = TerminalSize { cols: 80, rows: 24 };

pub(super) struct RunOpening<'opener> {
	at: ZonedDateTime,
	event_opener: &'opener EventOpener,
	retention: Duration,
}

impl<'opener> RunOpening<'opener> {
	pub(super) fn local(
		at: Timestamp,
		retention: Duration,
		event_opener: &'opener EventOpener,
	) -> Self {
		Self::new(
			at.to_zoned_datetime(TimeZone::system()),
			retention,
			event_opener,
		)
	}

	pub(super) const fn new(
		at: ZonedDateTime,
		retention: Duration,
		event_opener: &'opener EventOpener,
	) -> Self {
		Self {
			at,
			event_opener,
			retention,
		}
	}

	pub(super) fn open<'stdio>(
		self,
		stdio: &'stdio mut Stdio,
		root: &Path,
		header: &RunHeaderInput,
		mode: Mode,
		#[cfg(feature = "report")] report_config: Option<ReportConfig>,
	) -> Result<(Recorder<'stdio>, RunLock, bool), LogError> {
		let at = self.at.timestamp();
		let window = mode
			.live
			.then(|| stdio.size().unwrap_or(SIZELESS_LIVE_SIZE));
		let id = RunId::new(self.at, header.process.clone(), header.pid);
		let (_id, run_dir) = create(root, id)?;
		let (event_writer, lock) =
			prepare(root, &run_dir, self.event_opener).inspect_err(|_failure| discard(&run_dir))?;
		let unswept = sweep(root, at, self.retention, &run_dir).is_err();
		let recorder = Recorder::new(
			stdio,
			run_dir,
			event_writer,
			mode,
			window,
			at,
			#[cfg(feature = "report")]
			report_config,
		);
		Ok((recorder, lock, unswept))
	}

	pub(super) fn open_plain<'stdio>(
		self,
		stdio: &'stdio mut Stdio,
		root: &Path,
		header: &RunHeaderInput,
		mode: Mode,
	) -> Result<(Recorder<'stdio>, RunLock, bool), LogError> {
		self.open(
			stdio,
			root,
			header,
			mode,
			#[cfg(feature = "report")]
			None,
		)
	}
}

fn discard(run_dir: &Path) {
	let _discarded = fs::remove_dir_all(run_dir);
}

fn prepare(
	root: &Path,
	run_dir: &Path,
	event_opener: &EventOpener,
) -> Result<(EventWriter, RunLock), LogError> {
	let writer = event_opener(run_dir).map_err(CreateError::creating(run_dir))?;
	let lock = RunLock::hold(run_dir).map_err(CreateError::creating(run_dir))?;
	point_latest(root, run_dir).map_err(CreateError::creating(root))?;
	Ok((EventWriter::new(writer), lock))
}

pub(super) fn record_start(
	recorder: &mut Recorder<'_>,
	header: RunHeaderInput,
	unswept_root: Option<&Path>,
) -> Result<(), LogError> {
	let run_started = Event::RunStarted(header.into_header(recorder.size()));
	recorder
		.record(None, run_started)
		.and_then(|()| {
			unswept_root.map_or(Ok(()), |root| {
				let warning = prose!("cannot remove expired runs under {}", path::file(root));
				recorder.record(None, Event::Warn(Notice::from(warning)))
			})
		})
		.and_then(|()| recorder.flush())?;
	Ok(())
}
