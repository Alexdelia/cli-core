use std::fmt::{self, Debug, Formatter};
use std::path::Path;
use std::time::Duration;

use clock::Clock;
use ui::{Fragment, Label, Notice, ReportDetailBlock, ReportOutcome, ReportProgress, ReportRowId};

use super::row_hold::RowHold;
use super::running_count::RunningCount;
use crate::journal::Journal;

#[must_use]
pub struct ReportRowHandle<'session> {
	clock: &'session dyn Clock,
	hold: RowHold<'session>,
	id: ReportRowId,
	journal: &'session Journal,
	label: Label,
}

impl Debug for ReportRowHandle<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("ReportRowHandle")
			.field("id", &self.id)
			.finish_non_exhaustive()
	}
}

impl<'session> ReportRowHandle<'session> {
	pub fn detail(&self, block: ReportDetailBlock) {
		self.journal
			.report()
			.detail(self.clock.now(), self.id, block);
	}

	pub fn error<N>(&self, notice: N)
	where
		N: Into<Notice>,
	{
		self.journal
			.error(self.clock.now(), Some(self.id.0), notice);
	}

	pub fn finished(self, outcome: ReportOutcome, duration: Duration) {
		self.journal
			.report()
			.finished(self.clock.now(), self.id, outcome, duration);
	}

	#[must_use]
	pub const fn id(&self) -> ReportRowId {
		self.id
	}

	pub fn info(&self, fragment_list: Vec<Fragment>) {
		self.journal
			.info(self.clock.now(), Some(self.id.0), fragment_list);
	}

	pub fn log_pointer(&self, path: &Path) {
		self.journal
			.report()
			.log_pointer(self.clock.now(), self.id, path.to_path_buf());
	}

	pub(super) fn open(
		clock: &'session dyn Clock,
		id: ReportRowId,
		journal: &'session Journal,
		label: Label,
		running: &'session RunningCount,
	) -> Self {
		journal.report().waiting(clock.now(), id, label.clone());
		Self {
			clock,
			hold: RowHold::new(running),
			id,
			journal,
			label,
		}
	}

	pub fn progress(&self, progress: ReportProgress) {
		self.journal
			.report()
			.progress(self.clock.now(), self.id, progress);
	}

	pub fn started(&self) {
		self.hold.take();
		self.journal
			.report()
			.started(self.clock.now(), self.id, self.label.clone());
	}

	pub fn waiting(&self) {
		if self.hold.release() {
			self.journal
				.report()
				.waiting(self.clock.now(), self.id, self.label.clone());
		}
	}

	pub fn warn<N>(&self, notice: N)
	where
		N: Into<Notice>,
	{
		self.journal.warn(self.clock.now(), Some(self.id.0), notice);
	}
}
