#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Interaction {
	Attached,
	Passthrough,
	Recorded,
}

impl Interaction {
	pub(super) const fn without_passthrough(self) -> Self {
		match self {
			Self::Attached => Self::Attached,
			Self::Passthrough | Self::Recorded => Self::Recorded,
		}
	}
}
