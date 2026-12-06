use std::future;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::Poll;
use std::time::Duration;

use crate::{Clock, Sleep};

#[derive(Debug)]
pub struct ManualClock {
	elapsed: Arc<Mutex<Duration>>,
	start: jiff::Timestamp,
}

impl ManualClock {
	pub fn advance(&self, duration: Duration) {
		let mut elapsed = self.elapsed.lock().unwrap_or_else(PoisonError::into_inner);
		*elapsed = elapsed.saturating_add(duration);
	}

	#[must_use]
	pub fn at(start: jiff::Timestamp) -> Self {
		Self {
			elapsed: Arc::new(Mutex::new(Duration::ZERO)),
			start,
		}
	}

	fn read(&self) -> Duration {
		read(&self.elapsed)
	}
}

impl Clock for ManualClock {
	fn detached(&self) -> Arc<dyn Clock> {
		Arc::new(Self {
			elapsed: Arc::clone(&self.elapsed),
			start: self.start,
		})
	}

	fn elapsed(&self) -> Duration {
		self.read()
	}

	fn now(&self) -> jiff::Timestamp {
		self.start
			.checked_add(self.read())
			.unwrap_or(jiff::Timestamp::MAX)
	}

	fn sleep(&self, duration: Duration) -> Sleep {
		self.advance(duration);
		Box::pin(future::ready(()))
	}

	fn sleep_until(&self, deadline: Duration) -> Sleep {
		let elapsed = Arc::clone(&self.elapsed);
		Box::pin(future::poll_fn(move |_| {
			if read(&elapsed) >= deadline {
				Poll::Ready(())
			} else {
				Poll::Pending
			}
		}))
	}
}

fn read(elapsed: &Mutex<Duration>) -> Duration {
	*elapsed.lock().unwrap_or_else(PoisonError::into_inner)
}
