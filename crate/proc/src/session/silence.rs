use std::future;
use std::time::Duration;

use clock::{Clock, Sleep};

pub(super) const SILENCE: Duration = Duration::from_millis(50);

#[derive(Default)]
pub(super) struct Silence(Option<Sleep>);

impl Silence {
	pub(super) fn clear(&mut self) {
		self.0 = None;
	}

	pub(super) async fn ended(&mut self) {
		match self.0.as_mut() {
			Some(sleep) => sleep.await,
			None => future::pending().await,
		}
	}

	pub(super) fn restart(&mut self, clock: &dyn Clock) {
		self.0 = Some(clock.sleep(SILENCE));
	}
}
