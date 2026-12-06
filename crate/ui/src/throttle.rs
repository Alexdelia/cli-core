use jiff::{SignedDuration, Timestamp};

const INTERVAL: SignedDuration = SignedDuration::from_millis(50);

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Throttle {
	last: Option<Timestamp>,
}

impl Throttle {
	pub(crate) fn due(&self, at: Timestamp) -> bool {
		self.last
			.is_none_or(|last| at < last || at.duration_since(last) >= INTERVAL)
	}

	pub(crate) const fn mark(&mut self, at: Timestamp) {
		self.last = Some(at);
	}
}
