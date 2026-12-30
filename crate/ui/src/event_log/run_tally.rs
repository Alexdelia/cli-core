use std::mem;

use jiff::Timestamp;

#[cfg(feature = "report")]
use crate::event::ReportRowId;
use crate::event::{Event, TaskId, TaskOutcome};
#[cfg(feature = "report")]
use crate::report::ReportOutcome;

#[derive(Debug, Default)]
pub(super) struct RunTally {
	cached: Option<u64>,
	failed: bool,
	failed_count: Option<u64>,
	passed: u64,
	#[cfg(feature = "report")]
	report_open: Vec<ReportRowId>,
	running_list: Vec<(TaskId, Timestamp)>,
	skipped: Option<u64>,
	total: u64,
	waiting: u64,
}

impl RunTally {
	pub(super) const fn count(&mut self, outcome: TaskOutcome) {
		#[cfg(feature = "report")]
		if self.failed_count.is_some() {
			return;
		}
		match outcome {
			TaskOutcome::Failed => self.failed = true,
			TaskOutcome::Passed => self.passed = self.passed.saturating_add(1),
			TaskOutcome::Skipped => {}
		}
	}

	#[cfg(feature = "report")]
	fn count_report(&mut self, outcome: ReportOutcome) {
		match outcome {
			ReportOutcome::Passed => {
				self.passed = self.passed.saturating_add(1);
				self.total = self.total.saturating_add(1);
			}
			ReportOutcome::Failed => {
				self.failed = true;
				increase(&mut self.failed_count);
				self.total = self.total.saturating_add(1);
			}
			ReportOutcome::Cached => increase(&mut self.cached),
			ReportOutcome::Skipped => increase(&mut self.skipped),
			ReportOutcome::Waiting => self.waiting = self.waiting.saturating_add(1),
		}
	}

	pub(super) const fn outcome(&self, forced_failure: bool) -> TaskOutcome {
		if forced_failure || self.failed || self.waiting > 0 {
			TaskOutcome::Failed
		} else {
			TaskOutcome::Passed
		}
	}

	#[cfg(feature = "report")]
	pub(super) const fn report() -> Self {
		Self {
			cached: Some(0),
			failed: false,
			failed_count: Some(0),
			passed: 0,
			report_open: Vec::new(),
			running_list: Vec::new(),
			skipped: Some(0),
			total: 0,
			waiting: 0,
		}
	}

	#[cfg(feature = "report")]
	pub(super) fn report_finished(&mut self, id: ReportRowId, outcome: ReportOutcome) {
		if let Some(index) = self.report_open.iter().position(|open| *open == id) {
			let _removed = self.report_open.remove(index);
		}
		self.count_report(outcome);
	}

	#[cfg(feature = "report")]
	pub(super) fn report_started(&mut self, id: ReportRowId, _at: Timestamp) {
		if !self.report_open.contains(&id) {
			self.report_open.push(id);
		}
	}

	#[cfg(feature = "report")]
	pub(super) fn report_waiting(&mut self, id: ReportRowId) {
		if !self.report_open.contains(&id) {
			self.report_open.push(id);
		}
	}

	pub(super) fn start(&mut self, id: TaskId, at: Timestamp) {
		#[cfg(not(feature = "report"))]
		{
			self.total = self.total.saturating_add(1);
		}
		#[cfg(feature = "report")]
		if self.failed_count.is_none() {
			self.total = self.total.saturating_add(1);
		}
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
			cached: self.cached,
			duration_ms,
			failed: self.failed_count,
			outcome,
			passed: self.passed,
			skipped: self.skipped,
			total: self.total,
			waiting: self.waiting,
		}
	}

	#[cfg(feature = "report")]
	pub(super) fn take_report_open(&mut self) -> Vec<ReportRowId> {
		mem::take(&mut self.report_open)
	}

	pub(super) fn take_running(&mut self) -> Vec<(TaskId, Timestamp)> {
		mem::take(&mut self.running_list)
	}
}

#[cfg(feature = "report")]
fn increase(count: &mut Option<u64>) {
	*count = count.map(|known| known.saturating_add(1));
}
