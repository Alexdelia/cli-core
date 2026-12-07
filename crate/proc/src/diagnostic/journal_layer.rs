use std::sync::Arc;

use clock::Clock;
use tracing::{Event, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;

use super::debug_entry::DebugEntry;
use crate::journal::Journal;

pub(super) struct JournalLayer {
	clock: Arc<dyn Clock>,
	journal: Journal,
}

impl JournalLayer {
	pub(super) fn new(journal: Journal, clock: Arc<dyn Clock>) -> Self {
		Self { clock, journal }
	}
}

impl<S: Subscriber> Layer<S> for JournalLayer {
	fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
		DebugEntry::of(event).send(&self.journal, self.clock.now());
	}
}
