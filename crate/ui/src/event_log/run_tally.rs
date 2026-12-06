use std::mem;

use jiff::Timestamp;

use crate::event::{Event, TaskId, TaskOutcome};

#[derive(Debug, Default)]
pub(super) struct RunTally {
	failed: bool,
	passed: u64,
	running_list: Vec<(TaskId, Timestamp)>,
	total: u64,
}

impl RunTally {
	pub(super) const fn count(&mut self, outcome: TaskOutcome) {
		match outcome {
			TaskOutcome::Failed => self.failed = true,
			TaskOutcome::Passed => self.passed = self.passed.saturating_add(1),
			TaskOutcome::Skipped => {}
		}
	}

	pub(super) const fn outcome(&self, forced_failure: bool) -> TaskOutcome {
		if forced_failure || self.failed {
			TaskOutcome::Failed
		} else {
			TaskOutcome::Passed
		}
	}

	pub(super) fn start(&mut self, id: TaskId, at: Timestamp) {
		self.total = self.total.saturating_add(1);
		self.running_list.push((id, at));
	}

	pub(super) fn stop(&mut self, id: TaskId) -> bool {
		let Some(index) = self
			.running_list
			.iter()
			.position(|&(running, _)| running == id)
		else {
			return false;
		};
		let _stopped = self.running_list.remove(index);
		true
	}

	pub(super) const fn summary(&self, outcome: TaskOutcome, duration_ms: u64) -> Event {
		Event::Summary {
			duration_ms,
			outcome,
			passed: self.passed,
			total: self.total,
		}
	}

	pub(super) fn take_running(&mut self) -> Vec<(TaskId, Timestamp)> {
		mem::take(&mut self.running_list)
	}
}
