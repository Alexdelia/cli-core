use clock::Clock;

use crate::journal::Journal;

pub(super) struct HeldLive<'live> {
	clock: &'live dyn Clock,
	journal: &'live Journal,
}

impl<'live> HeldLive<'live> {
	pub(super) async fn hold(journal: &'live Journal, clock: &'live dyn Clock) -> Self {
		let held = Self { clock, journal };
		journal.hold_live(clock.now());
		journal.flushed().await;
		held
	}
}

impl Drop for HeldLive<'_> {
	fn drop(&mut self) {
		self.journal.release_live(self.clock.now());
	}
}
