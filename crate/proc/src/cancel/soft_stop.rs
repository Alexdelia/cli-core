use super::{LeaderSide, Step, TokenTree};
use crate::program::InterruptScope;
use crate::runner::Signal;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SoftStop {
	#[default]
	Forward,
	InterruptLeader,
	InterruptLeaderChild,
	Terminate,
}

impl SoftStop {
	pub(crate) const fn of(passing_through: bool, scope: InterruptScope) -> Self {
		match (passing_through, scope) {
			(true, _) => Self::Terminate,
			(false, InterruptScope::Leader) => Self::InterruptLeader,
			(false, InterruptScope::LeaderChild) => Self::InterruptLeaderChild,
			(false, InterruptScope::Group) => Self::Forward,
		}
	}

	pub(super) fn step(self, tree: &TokenTree) -> Step {
		match (self, tree.forwarded()) {
			(Self::Terminate, _) => Step::Signal(Signal::Terminate),
			(Self::InterruptLeader, Signal::Interrupt) => {
				Step::LeaderSignal(Signal::Interrupt, LeaderSide::Leader)
			}
			(Self::InterruptLeaderChild, Signal::Interrupt) => {
				Step::LeaderSignal(Signal::Interrupt, LeaderSide::LeaderChild)
			}
			(_, signal) => Step::Signal(signal),
		}
	}
}
