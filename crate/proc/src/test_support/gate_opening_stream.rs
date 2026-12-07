use std::time::Duration;

use clock::Clock;

use super::gate::Gate;
use super::scripted_stream::ScriptedStream;
use crate::runner::LocalFuture;
use crate::signal_source::{Interrupt, InterruptStream};

pub(crate) struct GateOpeningStream<'clock> {
	clock: &'clock dyn Clock,
	gate: Gate,
	open_at: Duration,
	scripted: ScriptedStream<'clock>,
}

impl<'clock> GateOpeningStream<'clock> {
	pub(crate) fn new(
		scripted: ScriptedStream<'clock>,
		clock: &'clock dyn Clock,
		open_at: Duration,
		gate: Gate,
	) -> Self {
		Self {
			clock,
			gate,
			open_at,
			scripted,
		}
	}
}

impl InterruptStream for GateOpeningStream<'_> {
	fn next(&mut self) -> LocalFuture<'_, Option<Interrupt>> {
		Box::pin(async move {
			let interrupt = self.scripted.next().await;
			if interrupt.is_none() {
				let due = self.open_at.saturating_sub(self.clock.elapsed());
				self.clock.sleep(due).await;
				self.gate.open();
			}
			interrupt
		})
	}
}
