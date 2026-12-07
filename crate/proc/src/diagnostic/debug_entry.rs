use jiff::Timestamp;
use tracing::{Event, Level as TracingLevel};
use ui::Level;

use super::event_text::EventText;
use crate::journal::Journal;

#[derive(Debug)]
pub(crate) struct DebugEntry {
	level: Level,
	message: String,
	target: String,
}

impl DebugEntry {
	#[cfg(test)]
	pub(crate) fn message(&self) -> &str {
		&self.message
	}

	pub(crate) const fn new(level: Level, target: String, message: String) -> Self {
		Self {
			level,
			message,
			target,
		}
	}

	pub(super) fn of(event: &Event<'_>) -> Self {
		let mut text = EventText::default();
		event.record(&mut text);
		let metadata = event.metadata();
		Self {
			level: level(*metadata.level()),
			target: metadata.target().to_owned(),
			message: text.into_string(),
		}
	}

	pub(crate) fn send(self, journal: &Journal, at: Timestamp) {
		journal.debug(at, self.level, self.target, self.message);
	}
}

const fn level(level: TracingLevel) -> Level {
	match level {
		TracingLevel::TRACE => Level::Trace,
		TracingLevel::DEBUG => Level::Debug,
		TracingLevel::INFO => Level::Info,
		TracingLevel::WARN => Level::Warn,
		TracingLevel::ERROR => Level::Error,
	}
}
