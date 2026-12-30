use std::path::Path;
use std::time::Duration;

use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use super::event_opener::EventOpener;
use super::header_input::RunHeaderInput;
use super::log_error::LogError;
use super::log_folder::LogFolder;
use super::recorder::Recorder;
use crate::console::{Mode, Stdio};
use crate::event::{Event, Notice, TerminalSize};
use crate::prose;
#[cfg(feature = "report")]
use crate::report::ReportConfig;
use crate::resource::path;
use crate::run_dir::{RunId, sweep};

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
	) -> (Recorder<'stdio>, bool) {
		let at = self.at.timestamp();
		let window = mode
			.live
			.then(|| stdio.size().unwrap_or(SIZELESS_LIVE_SIZE));
		let id = RunId::new(self.at, header.process.clone(), header.pid);
		let folder = LogFolder::create(root, id, self.event_opener);
		let unswept =
			folder.lock.is_some() && sweep(root, at, self.retention, &folder.run_dir).is_err();
		let recorder = Recorder::new(
			stdio,
			folder,
			mode,
			window,
			at,
			#[cfg(feature = "report")]
			report_config,
		);
		(recorder, unswept)
	}

	pub(super) fn open_plain<'stdio>(
		self,
		stdio: &'stdio mut Stdio,
		root: &Path,
		header: &RunHeaderInput,
		mode: Mode,
	) -> (Recorder<'stdio>, bool) {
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

pub(super) fn record_start(
	recorder: &mut Recorder<'_>,
	header: RunHeaderInput,
	unswept_root: Option<&Path>,
) -> Result<(), LogError> {
	let run_started = Event::RunStarted(header.into_header(recorder.size()));
	let started = recorder.record(None, run_started);
	let warned = unswept_root.map_or(Ok(()), |root| {
		let warning = prose!("cannot remove expired runs under {}", path::file(root));
		recorder.record(None, Event::Warn(Notice::from(warning)))
	});
	let flushed = recorder.flush();
	started.and(warned).and(flushed)
}
