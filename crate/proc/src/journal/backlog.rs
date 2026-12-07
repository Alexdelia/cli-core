use jiff::Timestamp;
use ui::Level;

use super::close_state::CloseState;
use super::close_verdict::CloseVerdict;
use super::entry::Entry;
use super::queue_budget::QueuePermit;

pub(super) struct Backlog {
	dropped: u64,
	state: CloseState,
	unflushed_permit_list: Vec<QueuePermit>,
}

impl Backlog {
	pub(super) fn abandoned(&self) -> bool {
		self.state.abandoned()
	}

	pub(super) fn dropped_entry(&self, at: Timestamp) -> Entry {
		Entry::Debug {
			at,
			level: Level::Debug,
			target: module_path!().to_owned(),
			message: format!(
				"dropped {} output lines after a second interrupt",
				self.dropped
			),
		}
	}

	pub(super) fn hold_until_flushed(&mut self, permit: QueuePermit) {
		self.unflushed_permit_list.push(permit);
	}

	pub(super) fn keeps_output(&mut self) -> bool {
		let abandoned = self.abandoned();
		self.dropped = self.dropped.saturating_add(u64::from(abandoned));
		!abandoned
	}

	pub(super) const fn new(state: CloseState) -> Self {
		Self {
			dropped: 0,
			state,
			unflushed_permit_list: Vec::new(),
		}
	}

	pub(super) fn release_flushed(&mut self) {
		self.unflushed_permit_list.clear();
	}

	pub(super) fn summarize(&self) -> CloseVerdict {
		self.state.summarize()
	}
}
