use ui::TaskOutcome;

const STOPPED: &str = "stop asked, terminating the process group";
const TIMED_OUT: &str = "time limit passed, terminating the process group";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStop {
	Stopped,
	TimedOut,
}

impl RunStop {
	pub(super) const fn outcome(self) -> TaskOutcome {
		match self {
			Self::Stopped => TaskOutcome::Skipped,
			Self::TimedOut => TaskOutcome::Failed,
		}
	}

	pub(super) const fn reason(self) -> &'static str {
		match self {
			Self::Stopped => STOPPED,
			Self::TimedOut => TIMED_OUT,
		}
	}
}
