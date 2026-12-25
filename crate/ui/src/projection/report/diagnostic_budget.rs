use crate::report::ReportConfig;

#[derive(Clone, Copy, Debug)]
pub(crate) struct DiagnosticBudget {
	remaining: Option<usize>,
}

impl DiagnosticBudget {
	pub(crate) const fn is_used_up(self) -> bool {
		matches!(self.remaining, Some(0))
	}

	pub(crate) fn narrowed(self, config: ReportConfig) -> ReportConfig {
		self.remaining.map_or(config, |remaining| ReportConfig {
			detail_block_limit: config.detail_block_limit.min(remaining),
			diagnostic_limit: config.diagnostic_limit.min(remaining),
			..config
		})
	}

	pub(crate) const fn new(config: ReportConfig) -> Self {
		Self {
			remaining: config.run_diagnostic_cap(),
		}
	}

	pub(crate) fn spend(&mut self, count: usize) {
		self.remaining = self
			.remaining
			.map(|remaining| remaining.saturating_sub(count));
	}
}
