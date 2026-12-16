use crate::runner::EventSink;
use crate::{Event, EventPayload};

#[derive(Debug, Default)]
pub(crate) struct RecordingSink {
	event_list: Vec<Event>,
}

impl RecordingSink {
	#[must_use]
	pub(crate) fn event_list(&self) -> &[Event] {
		&self.event_list
	}

	#[must_use]
	pub(crate) fn payload_list(&self) -> Vec<&EventPayload> {
		self.event_list.iter().map(Event::payload).collect()
	}
}

impl EventSink for RecordingSink {
	fn emit(&mut self, event: Event) {
		self.event_list.push(event);
	}
}
