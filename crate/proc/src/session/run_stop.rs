use ui::TaskOutcome;

const OUTPUT_LIMIT: &str = "output limit passed, terminating the process group";
const STOPPED: &str = "stop asked, terminating the process group";
const TIMED_OUT: &str = "time limit passed, terminating the process group";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStop {
	OutputLimit,
	Stopped,
	TimedOut,
}

impl RunStop {
	pub(super) const fn outcome(self) -> TaskOutcome {
		match self {
			Self::Stopped => TaskOutcome::Skipped,
			Self::OutputLimit | Self::TimedOut => TaskOutcome::Failed,
		}
	}

	pub(super) const fn reason(self) -> &'static str {
		match self {
			Self::OutputLimit => OUTPUT_LIMIT,
			Self::Stopped => STOPPED,
			Self::TimedOut => TIMED_OUT,
		}
	}
}
