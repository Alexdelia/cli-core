use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::{ReportProgressRow, ReportRate};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportProgress {
	pub active_row_list: Vec<ReportProgressRow>,
	pub elapsed: Duration,
	pub eta: Option<Duration>,
	pub failed: u64,
	pub finished: u64,
	pub rate: Option<ReportRate>,
	pub total: u64,
	pub wait_row_list: Vec<ReportProgressRow>,
}

impl ReportProgress {
	#[must_use]
	pub const fn invariant_holds(&self) -> bool {
		self.finished <= self.total && self.failed <= self.finished
	}

	#[must_use]
	pub const fn new(total: u64) -> Self {
		Self {
			active_row_list: Vec::new(),
			elapsed: Duration::ZERO,
			eta: None,
			failed: 0,
			finished: 0,
			rate: None,
			total,
			wait_row_list: Vec::new(),
		}
	}

	#[must_use]
	pub const fn passed(&self) -> u64 {
		self.finished.saturating_sub(self.failed)
	}
}
