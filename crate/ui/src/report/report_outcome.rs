use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportOutcome {
	Cached,
	Failed,
	Passed,
	Skipped,
	Waiting,
}

impl ReportOutcome {
	#[must_use]
	pub const fn executed(self) -> bool {
		matches!(self, Self::Failed | Self::Passed)
	}

	#[must_use]
	pub const fn passed(self) -> bool {
		matches!(self, Self::Cached | Self::Passed)
	}

	#[must_use]
	pub const fn status(self) -> &'static str {
		match self {
			Self::Cached => "cached",
			Self::Failed => "failed",
			Self::Passed => "passed",
			Self::Skipped => "skipped",
			Self::Waiting => "waiting",
		}
	}
}
