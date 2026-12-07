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
	pub(super) const fn any(&self) -> bool {
		self.held.any()
	}

	pub(super) fn enter(&self) -> Hold<'_> {
		let hold = self.held.hold();
		self.started.notify_one();
		hold
	}

	pub(super) fn started(&self) -> Notified<'_> {
		self.started.notified()
	}
}
