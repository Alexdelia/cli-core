use std::cell::Cell;

#[must_use]
pub(super) struct Hold<'count>(&'count Cell<usize>);

impl<'count> Hold<'count> {
	pub(super) const fn new(count: &'count Cell<usize>) -> Self {
		Self(count)
	}
}

impl Drop for Hold<'_> {
	fn drop(&mut self) {
		self.0.set(self.0.get().saturating_sub(1));
	}
}
