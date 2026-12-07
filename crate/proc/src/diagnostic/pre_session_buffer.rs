use std::collections::VecDeque;
use std::mem;
use std::sync::{Arc, Mutex, PoisonError};

use jiff::Timestamp;
use tracing::{Event, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::layer::{Context, SubscriberExt as _};
use tracing_subscriber::registry;
use ui::Level;

use super::debug_entry::DebugEntry;
use crate::journal::Journal;

const BUFFER_LIMIT: usize = 1000;

#[derive(Clone, Debug)]
pub struct PreSessionBuffer {
	buffered: Arc<Mutex<Buffered>>,
	limit: usize,
}

#[derive(Debug, Default)]
pub(crate) struct Buffered {
	dropped: usize,
	entry_list: VecDeque<DebugEntry>,
}

impl Buffered {
	fn admit(&mut self, entry: DebugEntry, limit: usize) {
		if self.entry_list.len() == limit {
			drop(self.entry_list.pop_front());
			self.dropped = self.dropped.saturating_add(1);
		}
		self.entry_list.push_back(entry);
	}

	#[cfg(test)]
	pub(crate) const fn dropped(&self) -> usize {
		self.dropped
	}

	#[cfg(test)]
	pub(crate) const fn entry_list(&self) -> &VecDeque<DebugEntry> {
		&self.entry_list
	}

	#[cfg(test)]
	pub(crate) fn message_list(&self) -> Vec<String> {
		self.entry_list
			.iter()
			.map(|entry| entry.message().to_owned())
			.collect()
	}
}

impl Default for PreSessionBuffer {
	fn default() -> Self {
		Self::bounded(BUFFER_LIMIT)
	}
}

impl PreSessionBuffer {
	pub(crate) fn bounded(limit: usize) -> Self {
		Self {
			buffered: Arc::default(),
			limit,
		}
	}

	pub(crate) fn drain(&self) -> Buffered {
		mem::take(&mut *self.buffered.lock().unwrap_or_else(PoisonError::into_inner))
	}

	pub(crate) fn flush(&self, journal: &Journal, at: Timestamp) {
		let Buffered {
			entry_list,
			dropped,
		} = self.drain();
		for entry in entry_list {
			entry.send(journal, at);
		}
		if dropped > 0 {
			let notice = DebugEntry::new(
				Level::Warn,
				module_path!().to_owned(),
				format!("dropped {dropped} earlier debug records"),
			);
			notice.send(journal, at);
		}
	}

	pub(crate) fn push(&self, entry: DebugEntry) {
		self.buffered
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.admit(entry, self.limit);
	}

	#[must_use]
	pub fn subscriber(&self, filter: Targets) -> impl Subscriber + Send + Sync + use<> {
		registry().with(filter).with(self.clone())
	}
}

impl<S: Subscriber> Layer<S> for PreSessionBuffer {
	fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
		self.push(DebugEntry::of(event));
	}
}
