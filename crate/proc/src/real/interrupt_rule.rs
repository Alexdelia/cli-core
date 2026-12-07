use std::future;
use std::time::Duration;

use clock::{Clock, Sleep};

const INTERRUPT: u8 = 0x03;
const SECOND_WINDOW: Duration = Duration::from_secs(2);
const STILL_ALIVE: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(crate) struct InterruptRule {
	last: Option<Duration>,
	still_alive: Option<Sleep>,
}

impl InterruptRule {
	pub(crate) fn cancels(&mut self, key: &[u8], clock: &dyn Clock) -> bool {
		key.iter()
			.filter(|byte| **byte == INTERRUPT)
			.any(|_| self.pressed(clock))
	}

	pub(crate) async fn expired(&mut self) {
		match self.still_alive.as_mut() {
			Some(still_alive) => {
				still_alive.await;
				self.still_alive = None;
			}
			None => future::pending().await,
		}
	}

	fn pressed(&mut self, clock: &dyn Clock) -> bool {
		let now = clock.elapsed();
		let second = self
			.last
			.is_some_and(|last| now.saturating_sub(last) <= SECOND_WINDOW);
		self.last = Some(now);
		let _: &mut Sleep = self
			.still_alive
			.get_or_insert_with(|| clock.sleep(STILL_ALIVE));
		second
	}
}
