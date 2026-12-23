use std::path::PathBuf;
use std::time::Duration;

use jiff::Timestamp;
use tokio::sync::futures::Notified;
use ui::{Label, ReportDetailBlock, ReportOutcome, ReportProgress, ReportRowId};

use super::Journal;
use crate::error::ProcError;
use crate::journal::entry::Entry;
use crate::journal::report_entry::ReportEntry;

#[derive(Clone, Copy)]
pub(crate) struct ReportJournal<'journal> {
	journal: &'journal Journal,
}

impl<'journal> ReportJournal<'journal> {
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
		self.send_change(ReportEntry::RowFinished {
			at,
			duration,
			id,
			outcome,
		});
	}

	pub(crate) fn live_changed(self) -> Notified<'journal> {
		self.journal.live_change.notified()
	}

	pub(crate) fn log_pointer(self, at: Timestamp, id: ReportRowId, path: PathBuf) {
		self.send(ReportEntry::LogPointer { at, id, path });
	}

	pub(super) const fn new(journal: &'journal Journal) -> Self {
		Self { journal }
	}

	pub(crate) fn progress(self, at: Timestamp, id: ReportRowId, progress: ReportProgress) {
		self.send_change(ReportEntry::Progress {
			at,
			id,
			progress: Box::new(progress),
		});
	}

	pub(crate) fn row_id(self) -> Result<ReportRowId, ProcError> {
		self.journal.allocate_id().map(ReportRowId)
	}

	fn send(self, entry: ReportEntry) {
		self.journal.send(Entry::Report(entry));
	}

	fn send_change(self, entry: ReportEntry) {
		self.send(entry);
		self.journal.live_change.notify_one();
	}

	pub(crate) fn settle_live(self) {
		self.send(ReportEntry::SettleLive);
	}

	pub(crate) fn started(self, at: Timestamp, id: ReportRowId, label: Label) {
		self.send_change(ReportEntry::RowStarted { at, id, label });
	}

	pub(crate) fn waiting(self, at: Timestamp, id: ReportRowId, label: Label) {
		self.send_change(ReportEntry::RowWaiting { at, id, label });
	}
}
