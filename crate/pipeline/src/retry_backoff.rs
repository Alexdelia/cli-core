use std::time::Duration;

const QUEUE_CAP: Duration = Duration::from_millis(20);
const QUEUE_START: Duration = Duration::from_millis(2);
const SLOT_CAP: Duration = Duration::from_millis(100);
const SLOT_START: Duration = Duration::from_millis(10);

pub(crate) struct RetryBackoff {
	cap: Duration,
	next: Duration,
}

impl RetryBackoff {
	pub(crate) fn advance(&mut self) {
		self.next = self.next.saturating_mul(2).min(self.cap);
	}

	pub(crate) const fn delay(&self) -> Duration {
		self.next
	}

	pub(crate) const fn for_queue() -> Self {
		Self {
			cap: QUEUE_CAP,
			next: QUEUE_START,
		}
	}

	pub(crate) const fn for_slot() -> Self {
		Self {
			cap: SLOT_CAP,
			next: SLOT_START,
		}
	}
}
