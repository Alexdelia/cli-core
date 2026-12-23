use tokio::sync::Notify;
use tokio::sync::futures::Notified;

use super::held_count::HeldCount;
use super::hold::Hold;

#[derive(Default)]
pub(super) struct RunningCount {
	held: HeldCount,
	started: Notify,
}

impl RunningCount {
	pub(super) fn any(&self) -> bool {
		self.held.any()
	}

	pub(super) fn enter(&self) -> Hold<'_> {
		self.raise();
		Hold::new(&self.held)
	}

	#[cfg(feature = "report")]
	pub(super) fn lower(&self) {
		self.held.lower();
	}

	pub(super) fn raise(&self) {
		self.held.raise();
		self.started.notify_one();
	}

	pub(super) fn started(&self) -> Notified<'_> {
		self.started.notified()
	}
}
