use std::os::fd::{AsFd as _, BorrowedFd};

use clock::Clock;

use super::held_live::HeldLive;
use super::terminal_lease::TerminalLease;
use crate::journal::Journal;
use crate::runner::LocalFuture;

pub(super) struct HeldTerminal<'terminal> {
	_live: HeldLive<'terminal>,
	lease: TerminalLease<'terminal>,
}

impl<'terminal> HeldTerminal<'terminal> {
	pub(super) fn hold(
		journal: &'terminal Journal,
		clock: &'terminal dyn Clock,
		lease: TerminalLease<'terminal>,
	) -> LocalFuture<'terminal, Option<Self>> {
		Box::pin(async move {
			let live = HeldLive::hold(journal, clock).await;
			lease
				.input()
				.in_foreground()
				.then_some(Self { _live: live, lease })
		})
	}

	pub(super) fn input(&self) -> BorrowedFd<'terminal> {
		self.lease.input().as_fd()
	}
}
