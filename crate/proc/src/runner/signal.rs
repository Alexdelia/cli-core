#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
	Interrupt,
	Kill,
	Terminate,
}

impl Signal {
	#[must_use]
	pub const fn number(self) -> i32 {
		match self {
			Self::Interrupt => 2,
			Self::Terminate => 15,
			Self::Kill => 9,
		}
	}
}
