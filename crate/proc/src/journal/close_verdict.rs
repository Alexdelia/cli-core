#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CloseVerdict {
	abandoned: bool,
	failed: bool,
}

impl CloseVerdict {
	pub(super) const fn abandoned(self) -> bool {
		self.abandoned
	}

	pub(super) const fn failed(self) -> bool {
		self.failed
	}

	pub(super) const fn new(abandoned: bool, failed: bool) -> Self {
		Self { abandoned, failed }
	}
}
