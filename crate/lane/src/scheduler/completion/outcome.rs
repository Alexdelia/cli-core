use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{JobId, WorkId};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum WorkOutcome {
	Cancelled,
	Crashed(String),
	Failed,
	Passed,
	Skipped,
	TimedOut,
}

impl WorkOutcome {
	#[must_use]
	pub const fn failed(&self) -> bool {
		matches!(self, Self::Crashed(_) | Self::Failed | Self::TimedOut)
	}

	#[must_use]
	pub const fn success(&self) -> bool {
		matches!(self, Self::Passed)
	}
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkReport {
	job_id: JobId,
	outcome: WorkOutcome,
	started_at: Option<Duration>,
	took: Duration,
	work_id: WorkId,
}

impl WorkReport {
	#[must_use]
	pub const fn job_id(&self) -> &JobId {
		&self.job_id
	}

	#[must_use]
	pub const fn new(
		job_id: JobId,
		work_id: WorkId,
		outcome: WorkOutcome,
		started_at: Option<Duration>,
		took: Duration,
	) -> Self {
		Self {
			job_id,
			outcome,
			started_at,
			took,
			work_id,
		}
	}

	#[must_use]
	pub const fn outcome(&self) -> &WorkOutcome {
		&self.outcome
	}

	#[must_use]
	pub const fn started_at(&self) -> Option<Duration> {
		self.started_at
	}

	#[must_use]
	pub const fn took(&self) -> Duration {
		self.took
	}

	#[must_use]
	pub const fn work_id(&self) -> &WorkId {
		&self.work_id
	}
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunReport {
	cancelled: bool,
	failed_count: usize,
	passed_count: usize,
	success: bool,
	took: Duration,
	work_report_list: Vec<WorkReport>,
}

impl RunReport {
	#[must_use]
	pub const fn cancelled(&self) -> bool {
		self.cancelled
	}

	#[must_use]
	pub const fn failed_count(&self) -> usize {
		self.failed_count
	}

	#[must_use]
	pub fn new(cancelled: bool, took: Duration, work_report_list: Vec<WorkReport>) -> Self {
		let mut failed_count: usize = 0;
		let mut passed_count: usize = 0;
		for report in &work_report_list {
			if report.outcome().failed() {
				failed_count = failed_count.saturating_add(1);
			}
			if report.outcome().success() {
				passed_count = passed_count.saturating_add(1);
			}
		}
		let success = !cancelled && passed_count == work_report_list.len();
		Self {
			cancelled,
			failed_count,
			passed_count,
			success,
			took,
			work_report_list,
		}
	}

	#[must_use]
	pub const fn passed_count(&self) -> usize {
		self.passed_count
	}

	#[must_use]
	pub const fn success(&self) -> bool {
		self.success
	}

	#[must_use]
	pub const fn took(&self) -> Duration {
		self.took
	}

	#[must_use]
	pub fn work_report_list(&self) -> &[WorkReport] {
		&self.work_report_list
	}
}
