use std::sync::atomic::{AtomicUsize, Ordering};

use super::hold::Hold;

#[derive(Default)]
pub(super) struct HeldCount(AtomicUsize);

impl HeldCount {
	pub(super) fn any(&self) -> bool {
		self.0.load(Ordering::Relaxed) > 0
	}

	pub(super) fn hold(&self) -> Hold<'_> {
		self.raise();
		Hold::new(self)
	}

	pub(super) fn lower(&self) {
		let _previous = self.0.fetch_sub(1, Ordering::Relaxed);
	}

	pub(super) fn raise(&self) {
		let _previous = self.0.fetch_add(1, Ordering::Relaxed);
	}
}
