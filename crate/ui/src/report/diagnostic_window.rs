use super::{ReportConfig, WindowedList};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticSelection<T> {
	pub failing: WindowedList<T>,
	pub untouched: Vec<T>,
}

#[derive(Clone, Copy, Debug)]
pub struct DiagnosticWindow {
	config: ReportConfig,
}

impl DiagnosticWindow {
	#[must_use]
	pub const fn failing_limit(&self) -> Option<usize> {
		if self.config.all {
			None
		} else {
			Some(self.config.diagnostic_limit)
		}
	}

	#[must_use]
	pub const fn new(config: ReportConfig) -> Self {
		Self { config }
	}

	#[must_use]
	pub fn select<T>(&self, failing: Vec<T>, untouched: Vec<T>) -> DiagnosticSelection<T> {
		let total = failing.len();
		let shown: Vec<T> = match self.failing_limit() {
			Some(limit) => failing.into_iter().take(limit).collect(),
			None => failing,
		};
		let hidden = total.saturating_sub(shown.len());
		let selected_untouched = if self.untouched_visible() {
			untouched
		} else {
			Vec::new()
		};
		DiagnosticSelection {
			failing: WindowedList { hidden, shown },
			untouched: selected_untouched,
		}
	}

	#[must_use]
	pub const fn untouched_visible(&self) -> bool {
		self.config.all
	}
}
