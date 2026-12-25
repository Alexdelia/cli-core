use std::path::PathBuf;
use std::time::Duration;

use jiff::Timestamp;
use ui::{Label, ReportDetailBlock, ReportOutcome, ReportProgress, ReportRowId};

use super::Journal;
use super::entry::Entry;
use super::report_entry::ReportEntry;
use crate::error::ProcError;

#[derive(Clone, Copy)]
pub(crate) struct ReportSender<'journal>(&'journal Journal);

impl<'journal> ReportSender<'journal> {
	pub(crate) fn detail(self, at: Timestamp, id: ReportRowId, block: ReportDetailBlock) {
		self.send(ReportEntry::Detail {
			at,
			block: Box::new(block),
			id,
		});
	}

	pub(crate) fn finished(
		self,
		at: Timestamp,
		id: ReportRowId,
		outcome: ReportOutcome,
		duration: Duration,
	) {
		self.send(ReportEntry::RowFinished {
			at,
			duration,
			id,
			outcome,
		});
	}

	pub(crate) fn log_pointer(self, at: Timestamp, id: ReportRowId, path: PathBuf) {
		self.send(ReportEntry::LogPointer { at, id, path });
	}

	pub(super) const fn new(journal: &'journal Journal) -> Self {
		Self(journal)
	}

	pub(crate) fn progress(self, at: Timestamp, id: ReportRowId, progress: ReportProgress) {
		self.send(ReportEntry::Progress {
			at,
			id,
			progress: Box::new(progress),
		});
	}

	pub(crate) fn row(self) -> Result<ReportRowId, ProcError> {
		self.0.allocate_id().map(ReportRowId)
	}

	fn send(self, entry: ReportEntry) {
		self.0.send(Entry::Report(entry));
	}

	pub(crate) fn started(self, at: Timestamp, id: ReportRowId, label: Label) {
		self.send(ReportEntry::RowStarted { at, id, label });
	}

	pub(crate) fn waiting(self, at: Timestamp, id: ReportRowId, label: Label) {
		self.send(ReportEntry::RowWaiting { at, id, label });
	}
}
