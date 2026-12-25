use super::held_count::HeldCount;

#[must_use]
pub(super) struct Hold<'count>(&'count HeldCount);

impl<'count> Hold<'count> {
	pub(super) const fn new(count: &'count HeldCount) -> Self {
		Self(count)
	}
}

impl Drop for Hold<'_> {
	fn drop(&mut self) {
		self.0.lower();
	}
}
