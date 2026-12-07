use tokio_util::sync::CancellationToken;

use super::lease_cell::LeaseCell;
use super::terminal_access::TerminalAccess;
use super::terminal_input::TerminalInput;
use crate::runner::LocalFuture;

pub(crate) struct TerminalLease<'lease> {
	input: &'lease TerminalInput,
	leased: &'lease LeaseCell,
}

impl<'lease> TerminalLease<'lease> {
	pub(super) const fn input(&self) -> &'lease TerminalInput {
		self.input
	}

	pub(super) fn wait(
		input: Option<&'lease TerminalInput>,
		leased: &'lease LeaseCell,
		cancel: &'lease CancellationToken,
	) -> LocalFuture<'lease, TerminalAccess<'lease>> {
		Box::pin(async move {
			let Some(terminal_input) = input else {
				return TerminalAccess::Absent;
			};
			let taken = async {
				while !leased.try_take() {
					leased.released().await;
				}
			};
			tokio::select! {
				biased;
				() = taken => {}
				() = cancel.cancelled() => return TerminalAccess::Cancelled,
			}
			let lease = Self {
				input: terminal_input,
				leased,
			};
			if terminal_input.in_foreground() {
				TerminalAccess::Leased(lease)
			} else {
				TerminalAccess::Background
			}
		})
	}
}

impl Drop for TerminalLease<'_> {
	fn drop(&mut self) {
		self.leased.release();
	}
}
