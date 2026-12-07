use std::io;

use crate::runner::{Child, Signal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LeaderSide {
	Leader,
	LeaderChild,
}

impl LeaderSide {
	pub(crate) fn send(self, child: &mut dyn Child, signal: Signal) -> io::Result<()> {
		match self {
			Self::Leader => child.signal_leader(signal),
			Self::LeaderChild => child.signal_leader_child(signal),
		}
	}
}
