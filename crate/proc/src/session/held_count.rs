use std::cell::Cell;

use super::hold::Hold;

#[derive(Default)]
pub(super) struct HeldCount(Cell<usize>);

impl HeldCount {
	pub(super) const fn any(&self) -> bool {
		self.0.get() > 0
	}

	pub(super) fn hold(&self) -> Hold<'_> {
		self.0.set(self.0.get().saturating_add(1));
		Hold::new(&self.0)
	}
}
