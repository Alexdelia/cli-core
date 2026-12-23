use std::sync::atomic::{AtomicBool, Ordering};

use super::running_count::RunningCount;

pub(super) struct RowHold<'session> {
	held: AtomicBool,
	running: &'session RunningCount,
}

impl<'session> RowHold<'session> {
	pub(super) const fn new(running: &'session RunningCount) -> Self {
		Self {
			held: AtomicBool::new(false),
			running,
		}
	}

	pub(super) fn release(&self) -> bool {
		let released = self.held.swap(false, Ordering::Relaxed);
		if released {
			self.running.lower();
		}
		released
	}

	pub(super) fn take(&self) {
		if !self.held.swap(true, Ordering::Relaxed) {
			self.running.raise();
		}
	}
}

impl Drop for RowHold<'_> {
	fn drop(&mut self) {
		let _: bool = self.release();
	}
}
