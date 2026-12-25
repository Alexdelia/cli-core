use std::collections::VecDeque;
use std::io;
use std::time::Duration;

use clock::Clock;
use ui::{ChildExit, TerminalSize};

use super::recorded_task::RecordedTask;
use crate::runner::{Child, ChildEvent, LocalFuture, Signal};

pub(super) struct ReplayChild<'clock> {
	clock: &'clock dyn Clock,
	event_list: VecDeque<(Duration, ChildEvent)>,
	origin: Duration,
}

impl<'clock> ReplayChild<'clock> {
	pub(super) fn new(task: RecordedTask, clock: &'clock dyn Clock) -> Self {
		Self {
			clock,
			event_list: task.into_event_list(),
			origin: clock.elapsed(),
		}
	}
}

impl Child for ReplayChild<'_> {
	fn group_alive(&self) -> bool {
		false
	}

	fn has_exited(&mut self) -> bool {
		let offset = self.clock.elapsed().saturating_sub(self.origin);
		self.event_list.back().is_none_or(|last| last.0 <= offset)
	}

	fn next(&mut self) -> LocalFuture<'_, Option<ChildEvent>> {
		Box::pin(async move {
			let offset = self.event_list.front()?.0;
			let due = self
				.origin
				.saturating_add(offset)
				.saturating_sub(self.clock.elapsed());
			self.clock.sleep(due).await;
			self.event_list.pop_front().map(|(_, event)| event)
		})
	}

	fn pid(&self) -> Option<u32> {
		None
	}

	fn resize(&mut self, _size: TerminalSize) -> io::Result<()> {
		Ok(())
	}

	fn signal(&mut self, signal: Signal) -> io::Result<()> {
		if !self.event_list.is_empty() {
			let exit = ChildEvent::Exited(Some(ChildExit::Signal(signal.number())));
			self.event_list = VecDeque::from([(Duration::ZERO, exit)]);
		}
		Ok(())
	}
}
