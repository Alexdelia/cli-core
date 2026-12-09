use std::time::Duration;

const START: Duration = Duration::from_millis(10);
const CAP: Duration = Duration::from_millis(500);

pub(crate) struct RetryBackoff {
	next: Duration,
}

impl RetryBackoff {
	pub(crate) fn advance(&mut self) {
		self.next = self.next.saturating_mul(2).min(CAP);
	}

	pub(crate) const fn delay(&self) -> Duration {
		self.next
	}

	pub(crate) const fn new() -> Self {
		Self { next: START }
	}
}
