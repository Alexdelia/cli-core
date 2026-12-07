use std::time::Duration;

use clock::Clock;

use super::gate::Gate;
use crate::runner::LocalFuture;
use crate::signal_source::{Interrupt, InterruptStream};

pub(crate) struct GateWaitingStream<'clock> {
	clock: &'clock dyn Clock,
	due_at: Duration,
	gate: Gate,
	pending: Option<Interrupt>,
}

impl<'clock> GateWaitingStream<'clock> {
	pub(crate) const fn new(
		interrupt: Interrupt,
		clock: &'clock dyn Clock,
		due_at: Duration,
		gate: Gate,
	) -> Self {
		Self {
			pending: Some(interrupt),
			clock,
			due_at,
			gate,
		}
	}
}

impl InterruptStream for GateWaitingStream<'_> {
	fn next(&mut self) -> LocalFuture<'_, Option<Interrupt>> {
		Box::pin(async move {
			if self.pending.is_none() {
				self.gate.open();
				return None;
			}
			let due = self.due_at.saturating_sub(self.clock.elapsed());
			self.clock.sleep(due).await;
			self.gate.wait_entered();
			self.pending.take()
		})
	}
}
