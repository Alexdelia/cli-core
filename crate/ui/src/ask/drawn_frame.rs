use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[derive(Debug, Default)]
pub(crate) struct DrawnFrame {
	abandoned: AtomicBool,
	row: AtomicUsize,
}

impl DrawnFrame {
	pub(crate) fn abandon(&self) {
		self.abandoned.store(true, Ordering::Relaxed);
	}

	pub(crate) fn is_abandoned(&self) -> bool {
		self.abandoned.load(Ordering::Relaxed)
	}

	pub(crate) fn row(&self) -> usize {
		self.row.load(Ordering::Relaxed)
	}

	pub(crate) fn set_row(&self, row: usize) {
		self.row.store(row, Ordering::Relaxed);
	}
}
