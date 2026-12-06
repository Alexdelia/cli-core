use std::future;
use std::sync::Arc;
use std::time::Duration;

use tokio::time::{Instant, sleep, sleep_until};

use crate::{Clock, Sleep};

#[derive(Clone, Copy, Debug)]
pub struct SystemClock {
	started: Instant,
	wall_start: jiff::Timestamp,
}

impl SystemClock {
	#[must_use]
	pub fn at(wall: jiff::Timestamp) -> Self {
		Self {
			started: Instant::now(),
			wall_start: wall,
		}
	}

	#[must_use]
	pub fn start() -> Self {
		Self::at(jiff::Timestamp::now())
	}
}

impl Clock for SystemClock {
	fn detached(&self) -> Arc<dyn Clock> {
		Arc::new(*self)
	}

	fn elapsed(&self) -> Duration {
		self.started.elapsed()
	}

	fn now(&self) -> jiff::Timestamp {
		self.wall_start
			.checked_add(self.elapsed())
			.unwrap_or(jiff::Timestamp::MAX)
	}

	fn sleep(&self, duration: Duration) -> Sleep {
		Box::pin(sleep(duration))
	}

	fn sleep_until(&self, deadline: Duration) -> Sleep {
		match self.started.checked_add(deadline) {
			Some(instant) => Box::pin(sleep_until(instant)),
			None => Box::pin(future::pending()),
		}
	}
}
