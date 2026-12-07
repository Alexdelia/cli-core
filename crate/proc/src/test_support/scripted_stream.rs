use std::collections::VecDeque;
use std::time::Duration;

use clock::Clock;

use crate::runner::LocalFuture;
use crate::signal_source::{Interrupt, InterruptStream};

pub(crate) struct ScriptedStream<'clock> {
	clock: &'clock dyn Clock,
	origin: Duration,
	pending: VecDeque<(Duration, Interrupt)>,
}

impl<'clock> ScriptedStream<'clock> {
	pub(crate) fn new(clock: &'clock dyn Clock, interrupt_list: &[(Duration, Interrupt)]) -> Self {
		Self {
			clock,
			origin: clock.elapsed(),
			pending: interrupt_list.iter().copied().collect(),
		}
	}
}

impl InterruptStream for ScriptedStream<'_> {
	fn next(&mut self) -> LocalFuture<'_, Option<Interrupt>> {
		Box::pin(async move {
			let offset = self.pending.front()?.0;
			let due = self
				.origin
				.saturating_add(offset)
				.saturating_sub(self.clock.elapsed());
			self.clock.sleep(due).await;
			self.pending.pop_front().map(|(_, interrupt)| interrupt)
		})
	}
}
