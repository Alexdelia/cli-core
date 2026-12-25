use std::fmt::{self, Debug, Formatter};
use std::time::Duration;

use clock::Clock;
use ui::{Label, ReportDetailBlock, ReportOutcome, ReportProgress, ReportRowId};

use crate::journal::Journal;

#[must_use]
pub struct ReportRowHandle<'session> {
	clock: &'session dyn Clock,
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

	pub fn finished(self, outcome: ReportOutcome, duration: Duration) {
		self.journal
			.report()
			.finished(self.clock.now(), self.id, outcome, duration);
	}

	#[must_use]
	pub const fn id(&self) -> ReportRowId {
		self.id
	}

	pub(super) fn new(
		clock: &'session dyn Clock,
		id: ReportRowId,
		journal: &'session Journal,
		label: Label,
	) -> Self {
		Self {
			clock,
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
		self.journal
			.report()
			.started(self.clock.now(), self.id, self.label.clone());
	}

	pub fn waiting(&self) {
		self.journal
			.report()
			.waiting(self.clock.now(), self.id, self.label.clone());
	}
}
