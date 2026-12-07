use std::collections::VecDeque;
use std::time::Duration;

use clock::Clock;

use crate::runner::LocalFuture;
use crate::signal_source::WindowChangeStream;

pub(crate) struct ScriptedWindowStream<'clock> {
	clock: &'clock dyn Clock,
	origin: Duration,
	pending: VecDeque<Duration>,
}

impl<'clock> ScriptedWindowStream<'clock> {
	pub(crate) fn new(clock: &'clock dyn Clock, change_list: &[Duration]) -> Self {
		Self {
			clock,
			origin: clock.elapsed(),
			pending: change_list.iter().copied().collect(),
		}
	}
}

impl WindowChangeStream for ScriptedWindowStream<'_> {
	fn next(&mut self) -> LocalFuture<'_, Option<()>> {
		Box::pin(async move {
			let offset = self.pending.pop_front()?;
			let due = self
				.origin
				.saturating_add(offset)
				.saturating_sub(self.clock.elapsed());
			self.clock.sleep(due).await;
			Some(())
		})
	}
}
