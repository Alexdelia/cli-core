use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::progress_eta::{eta_duration, rate_per_second};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ProgressRate {
	unit: String,
	value: f64,
}

impl ProgressRate {
	#[must_use]
	pub fn new<Unit>(value: f64, unit: Unit) -> Self
	where
		Unit: Into<String>,
	{
		Self {
			unit: unit.into(),
			value,
		}
	}

	#[must_use]
	pub fn unit(&self) -> &str {
		&self.unit
	}

	#[must_use]
	pub const fn value(&self) -> f64 {
		self.value
	}
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ActiveWork {
	done: Option<usize>,
	elapsed: Duration,
	label: String,
	total: Option<usize>,
}

impl ActiveWork {
	#[must_use]
	pub const fn done(&self) -> Option<usize> {
		self.done
	}

	#[must_use]
	pub const fn elapsed(&self) -> Duration {
		self.elapsed
	}

	#[must_use]
	pub fn label(&self) -> &str {
		&self.label
	}

	#[must_use]
	pub fn new<Label>(
		label: Label,
		done: Option<usize>,
		total: Option<usize>,
		elapsed: Duration,
	) -> Self
	where
		Label: Into<String>,
	{
		Self {
			done,
			elapsed,
			label: label.into(),
			total,
		}
	}

	#[must_use]
	pub const fn total(&self) -> Option<usize> {
		self.total
	}
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WaitingWork {
	elapsed: Duration,
	label: String,
}

impl WaitingWork {
	#[must_use]
	pub const fn elapsed(&self) -> Duration {
		self.elapsed
	}

	#[must_use]
	pub fn label(&self) -> &str {
		&self.label
	}

	#[must_use]
	pub fn new<Label>(label: Label, elapsed: Duration) -> Self
	where
		Label: Into<String>,
	{
		Self {
			elapsed,
			label: label.into(),
		}
	}
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Progress {
	active_work_list: Vec<ActiveWork>,
	elapsed: Duration,
	eta: Option<Duration>,
	failed: usize,
	finished: usize,
	rate: Option<ProgressRate>,
	rate_unit: String,
	total: usize,
	waiting_work_list: Vec<WaitingWork>,
}

impl Progress {
	#[must_use]
	pub fn active_work_list(&self) -> &[ActiveWork] {
		&self.active_work_list
	}

	#[must_use]
	pub const fn elapsed(&self) -> Duration {
		self.elapsed
	}

	#[must_use]
	pub const fn eta(&self) -> Option<Duration> {
		self.eta
	}

	#[must_use]
	pub const fn failed(&self) -> usize {
		self.failed
	}

	#[must_use]
	pub const fn finished(&self) -> usize {
		self.finished
	}

	#[must_use]
	pub const fn invariant_holds(&self) -> bool {
		self.finished <= self.total && self.failed <= self.finished
	}

	#[must_use]
	pub fn new(total: usize) -> Self {
		Self {
			active_work_list: Vec::new(),
			elapsed: Duration::ZERO,
			eta: None,
			failed: 0,
			finished: 0,
			rate: None,
			rate_unit: "unit/s".to_owned(),
			total,
			waiting_work_list: Vec::new(),
		}
	}

	#[must_use]
	pub const fn rate(&self) -> Option<&ProgressRate> {
		self.rate.as_ref()
	}

	pub fn record_finished(&mut self, success: bool, elapsed: Duration) {
		self.finished = self.finished.saturating_add(1);
		if !success {
			self.failed = self.failed.saturating_add(1);
		}
		self.elapsed = elapsed;
		self.refresh_estimate();
	}

	fn refresh_estimate(&mut self) {
		self.rate = rate_per_second(self.finished, self.elapsed)
			.map(|value| ProgressRate::new(value, self.rate_unit.clone()));
		self.eta = eta_duration(self.finished, self.total, self.elapsed);
	}

	#[must_use]
	pub const fn remaining(&self) -> usize {
		self.total.saturating_sub(self.finished)
	}

	pub fn set_active_work_list(&mut self, active_work_list: Vec<ActiveWork>) {
		self.active_work_list = active_work_list;
	}

	pub fn set_elapsed(&mut self, elapsed: Duration) {
		self.elapsed = elapsed;
		self.refresh_estimate();
	}

	pub fn set_rate_unit<Unit>(&mut self, unit: Unit)
	where
		Unit: Into<String>,
	{
		self.rate_unit = unit.into();
		self.refresh_estimate();
	}

	pub fn set_waiting_work_list(&mut self, waiting_work_list: Vec<WaitingWork>) {
		self.waiting_work_list = waiting_work_list;
	}

	#[must_use]
	pub const fn total(&self) -> usize {
		self.total
	}

	#[must_use]
	pub fn waiting_work_list(&self) -> &[WaitingWork] {
		&self.waiting_work_list
	}
}
