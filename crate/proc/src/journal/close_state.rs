use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use super::close_verdict::CloseVerdict;
use super::queue_budget::QueueBudget;

const FAILED: u8 = 1;
const ABANDONED: u8 = 2;
const SUMMARIZED: u8 = 4;

#[derive(Clone)]
pub(super) struct CloseState {
	bit_set: Arc<AtomicU8>,
	budget: QueueBudget,
}

impl CloseState {
	pub(super) fn abandon(&self) -> bool {
		self.budget.release_all();
		self.raise(FAILED | ABANDONED)
	}

	pub(super) fn abandoned(&self) -> bool {
		self.bit_set.load(Ordering::Relaxed) & ABANDONED != 0
	}

	pub(super) fn fail(&self) -> bool {
		self.raise(FAILED)
	}

	pub(super) fn new(budget: QueueBudget) -> Self {
		Self {
			bit_set: Arc::default(),
			budget,
		}
	}

	fn raise(&self, flag: u8) -> bool {
		self.bit_set
			.try_update(Ordering::AcqRel, Ordering::Acquire, |state| {
				(state & SUMMARIZED == 0).then_some(state | flag)
			})
			.is_ok()
	}

	pub(super) fn summarize(&self) -> CloseVerdict {
		let state = self.bit_set.fetch_or(SUMMARIZED, Ordering::AcqRel);
		CloseVerdict::new(state & ABANDONED != 0, state & FAILED != 0)
	}
}
