use super::ReportOutcome;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReportShown {
	#[default]
	Every,
	Executed,
	Failed,
}

impl ReportShown {
	#[must_use]
	pub const fn shows(self, outcome: ReportOutcome) -> bool {
		match self {
			Self::Every => true,
			Self::Executed => outcome.executed(),
			Self::Failed => matches!(outcome, ReportOutcome::Failed),
		}
	}
}
