#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ConsoleState {
	Failed,
	Open,
	#[cfg(feature = "report")]
	Silent,
}

impl ConsoleState {
	pub(super) const fn is_open(self) -> bool {
		matches!(self, Self::Open)
	}

	pub(super) const fn takes_prompt(self) -> bool {
		match self {
			Self::Failed | Self::Open => true,
			#[cfg(feature = "report")]
			Self::Silent => false,
		}
	}
}
