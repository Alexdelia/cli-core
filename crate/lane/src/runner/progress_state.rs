use std::time::Duration;

use crate::{ActiveWork, Progress, WaitingWork};

#[derive(Debug)]
pub(crate) struct ProgressState {
	progress: Progress,
}

impl ProgressState {
	#[must_use]
	pub(crate) fn new(total: usize, rate_unit: &str) -> Self {
		let mut progress = Progress::new(total);
		progress.set_rate_unit(rate_unit);
		Self { progress }
	}

	pub(crate) fn record_finished(&mut self, failed: bool, elapsed: Duration) {
		self.progress.record_finished(!failed, elapsed);
	}

	pub(crate) fn refresh(
		&mut self,
		elapsed: Duration,
		active_work_list: Vec<ActiveWork>,
		waiting_work_list: Vec<WaitingWork>,
	) {
		self.progress.set_elapsed(elapsed);
		self.progress.set_active_work_list(active_work_list);
		self.progress.set_waiting_work_list(waiting_work_list);
	}

	#[must_use]
	pub(crate) fn snapshot(&self) -> Progress {
		self.progress.clone()
	}
}
