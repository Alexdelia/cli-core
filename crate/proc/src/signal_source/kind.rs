use crate::runner::Signal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interrupt {
	Hangup,
	Interrupt,
	Terminate,
}

impl Interrupt {
	#[must_use]
	pub const fn forwarded(self) -> Signal {
		match self {
			Self::Interrupt => Signal::Interrupt,
			Self::Terminate | Self::Hangup => Signal::Terminate,
		}
	}

	#[must_use]
	pub const fn number(self) -> i32 {
		match self {
			Self::Interrupt => 2,
			Self::Terminate => 15,
			Self::Hangup => 1,
		}
	}
}
