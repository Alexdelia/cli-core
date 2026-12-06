use std::time::Duration;

const START: Duration = Duration::from_millis(10);
const CAP: Duration = Duration::from_millis(500);

pub(crate) struct RetryBackoff {
	next: Duration,
}

impl RetryBackoff {
	pub(crate) const fn new() -> Self {
		Self { next: START }
	}

	pub(crate) fn next_delay(&mut self) -> Duration {
		let delay = self.next;
		self.next = delay.saturating_mul(2).min(CAP);
		delay
	}
}
