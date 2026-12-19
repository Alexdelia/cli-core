use std::time::Duration;

use crate::{Event, EventPayload, EventSink, RunId};
use clock::Clock;
use std::fmt;

pub struct EventStream<'run> {
	clock: &'run dyn Clock,
	run_id: RunId,
	sequence: u64,
	sink: &'run mut dyn EventSink,
	started_at: Duration,
}

impl EventStream<'_> {
	#[must_use]
	pub fn elapsed(&self) -> Duration {
		self.clock.elapsed().saturating_sub(self.started_at)
	}

	pub fn emit(&mut self, payload: EventPayload) {
		let event = Event::new(self.run_id.clone(), self.sequence, self.elapsed(), payload);
		self.sequence = self.sequence.saturating_add(1);
		self.sink.emit(event);
	}

	#[must_use]
	pub fn new<'run>(
		run_id: RunId,
		clock: &'run dyn Clock,
		started_at: Duration,
		sink: &'run mut dyn EventSink,
	) -> EventStream<'run> {
		EventStream {
			clock,
			run_id,
			sequence: 0,
			sink,
			started_at,
		}
	}
}

impl fmt::Debug for EventStream<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("EventStream")
			.field("run_id", &self.run_id)
			.field("sequence", &self.sequence)
			.finish_non_exhaustive()
	}
}
