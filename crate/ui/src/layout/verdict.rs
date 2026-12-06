use crate::event::TaskOutcome;
use crate::resource::Outcome;

pub(super) const fn run_verdict(outcome: TaskOutcome) -> Outcome {
	match outcome {
		TaskOutcome::Failed => Outcome::Ko,
		TaskOutcome::Passed | TaskOutcome::Skipped => Outcome::Ok,
	}
}

pub(super) const fn task_verdict(outcome: TaskOutcome) -> Outcome {
	match outcome {
		TaskOutcome::Failed => Outcome::Ko,
		TaskOutcome::Passed => Outcome::Ok,
		TaskOutcome::Skipped => Outcome::Skip,
	}
}
