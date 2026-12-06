use super::{ChildExit, TaskOutcome};
use crate::resource::Label;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FollowEnd {
	Failed { code: i32, task: Label },
	Gone,
	Interrupted,
	Passed,
	Unread,
}

impl FollowEnd {
	#[must_use]
	pub(crate) fn of(outcome: TaskOutcome, exit: Option<ChildExit>, task: &Label) -> Option<Self> {
		match (outcome, exit) {
			(TaskOutcome::Skipped, _) => None,
			(_, Some(ChildExit::Signal(_))) => Some(Self::Interrupted),
			(TaskOutcome::Passed, _) => Some(Self::Passed),
			(TaskOutcome::Failed, Some(ChildExit::Code(code))) => Some(Self::Failed {
				code,
				task: task.clone(),
			}),
			(TaskOutcome::Failed, None) => Some(Self::Gone),
		}
	}

	fn severity(&self) -> u8 {
		match self.clone() {
			Self::Passed => 0,
			Self::Gone | Self::Unread => 1,
			Self::Interrupted => 2,
			Self::Failed {
				code: _code,
				task: _task,
			} => 3,
		}
	}

	#[must_use]
	pub(crate) fn worse(self, other: Self) -> Self {
		if other.severity() > self.severity() {
			other
		} else {
			self
		}
	}
}
