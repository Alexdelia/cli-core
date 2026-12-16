use std::future::poll_fn;
use std::mem::take;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};

#[derive(Debug, Default)]
struct GateState {
	entered: bool,
	entered_waker_list: Vec<Waker>,
	released: bool,
	released_waker_list: Vec<Waker>,
}

#[derive(Debug, Default)]
pub(crate) struct FakeGate {
	state: Mutex<GateState>,
}

impl FakeGate {
	pub(crate) fn enter(&self) {
		let waker_list = {
			let mut state = lock_state(&self.state);
			state.entered = true;
			take(&mut state.entered_waker_list)
		};
		for waker in waker_list {
			waker.wake();
		}
	}

	#[must_use]
	pub(crate) fn new() -> Arc<Self> {
		Arc::new(Self::default())
	}

	pub(crate) fn release(&self) {
		let waker_list = {
			let mut state = lock_state(&self.state);
			state.released = true;
			take(&mut state.released_waker_list)
		};
		for waker in waker_list {
			waker.wake();
		}
	}

	pub(crate) async fn wait_entered(&self) {
		poll_fn(|context| {
			let mut state = lock_state(&self.state);
			if state.entered {
				Poll::Ready(())
			} else {
				state.entered_waker_list.push(context.waker().clone());
				Poll::Pending
			}
		})
		.await;
	}

	pub(crate) async fn wait_released(&self) {
		poll_fn(|context| {
			let mut state = lock_state(&self.state);
			if state.released {
				Poll::Ready(())
			} else {
				state.released_waker_list.push(context.waker().clone());
				Poll::Pending
			}
		})
		.await;
	}
}

fn lock_state(state: &Mutex<GateState>) -> MutexGuard<'_, GateState> {
	state.lock().unwrap_or_else(PoisonError::into_inner)
}
