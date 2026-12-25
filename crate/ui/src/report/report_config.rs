use super::{ReportShown, ReportStream, ReportTally};

pub const DEFAULT_DETAIL_BLOCK_LIMIT: usize = 32;
pub const DEFAULT_DETAIL_LINE_LIMIT: usize = 20;
pub const DEFAULT_DIAGNOSTIC_LIMIT: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportConfig {
	pub all: bool,
	pub detail_block_limit: usize,
	pub detail_line_limit: usize,
	pub diagnostic_limit: usize,
	pub run_diagnostic_limit: Option<usize>,
	pub shown: ReportShown,
	pub stream: ReportStream,
	pub tally: ReportTally,
	pub verbose: bool,
}

impl ReportConfig {
	pub(crate) const fn complete(self) -> Self {
		Self {
			all: true,
			run_diagnostic_limit: None,
			shown: ReportShown::Every,
			..self
		}
	}

	#[must_use]
	pub const fn detail_block_cap(&self) -> Option<usize> {
		if self.all {
			None
		} else {
			Some(self.detail_block_limit)
		}
	}

	#[must_use]
	pub const fn detail_line_cap(&self) -> Option<usize> {
		if self.all {
			None
		} else {
			Some(self.detail_line_limit)
		}
	}

	#[must_use]
	pub const fn run_diagnostic_cap(&self) -> Option<usize> {
		if self.all {
			None
		} else {
			self.run_diagnostic_limit
		}
	}
}

impl Default for ReportConfig {
	fn default() -> Self {
		Self {
			all: false,
			detail_block_limit: DEFAULT_DETAIL_BLOCK_LIMIT,
			detail_line_limit: DEFAULT_DETAIL_LINE_LIMIT,
			diagnostic_limit: DEFAULT_DIAGNOSTIC_LIMIT,
			run_diagnostic_limit: None,
			shown: ReportShown::Every,
			stream: ReportStream::Split,
			tally: ReportTally::Executed,
			verbose: false,
		}
	}
}
