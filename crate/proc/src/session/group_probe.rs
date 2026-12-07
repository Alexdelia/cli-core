use std::future;
use std::time::Duration;

use clock::{Clock, Sleep};

const PROBE_INTERVAL: Duration = Duration::from_millis(10);

#[derive(Default)]
pub(super) struct GroupProbe(Option<Sleep>);

impl GroupProbe {
	pub(super) async fn due(&mut self) {
		match self.0.as_mut() {
			Some(sleep) => sleep.await,
			None => future::pending().await,
		}
	}

	pub(super) fn restart(&mut self, clock: &dyn Clock) {
		self.0 = Some(clock.sleep(PROBE_INTERVAL));
	}

	pub(super) const fn waiting(&self) -> bool {
		self.0.is_some()
	}
}
