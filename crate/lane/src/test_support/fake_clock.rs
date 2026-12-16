use std::future::poll_fn;
use std::mem::take;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};
use std::time::Duration;

use clock::{Clock, Sleep};

#[derive(Debug, Default)]
struct FakeClockState {
	elapsed: Duration,
	waker_list: Vec<Waker>,
}

#[derive(Clone, Debug)]
pub(crate) struct FakeClock {
	start: jiff::Timestamp,
	state: Arc<Mutex<FakeClockState>>,
}

impl FakeClock {
	pub(crate) fn advance(&self, duration: Duration) {
		let waker_list = {
			let mut state = lock_state(&self.state);
			state.elapsed = state.elapsed.saturating_add(duration);
			take(&mut state.waker_list)
		};
		for waker in waker_list {
			waker.wake();
		}
	}

	#[must_use]
	pub(crate) fn new() -> Self {
		Self {
			start: jiff::Timestamp::UNIX_EPOCH,
			state: Arc::new(Mutex::new(FakeClockState::default())),
		}
	}

	#[must_use]
	pub(crate) fn now_duration(&self) -> Duration {
		lock_state(&self.state).elapsed
	}
}

impl Clock for FakeClock {
	fn detached(&self) -> Arc<dyn Clock> {
		Arc::new(self.clone())
	}

	fn elapsed(&self) -> Duration {
		self.now_duration()
	}

	fn now(&self) -> jiff::Timestamp {
		self.start
			.checked_add(self.elapsed())
			.unwrap_or(jiff::Timestamp::MAX)
	}

	fn sleep(&self, duration: Duration) -> Sleep {
		self.sleep_until(self.elapsed().saturating_add(duration))
	}

	fn sleep_until(&self, deadline: Duration) -> Sleep {
		let state = Arc::clone(&self.state);
		Box::pin(poll_fn(move |context| {
			let mut state_guard = lock_state(&state);
			if state_guard.elapsed >= deadline {
				Poll::Ready(())
			} else {
				state_guard.waker_list.push(context.waker().clone());
				Poll::Pending
			}
		}))
	}
}

fn lock_state(state: &Mutex<FakeClockState>) -> MutexGuard<'_, FakeClockState> {
	state.lock().unwrap_or_else(PoisonError::into_inner)
}
