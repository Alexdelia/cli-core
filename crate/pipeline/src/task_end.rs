use crate::TaskId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotRunReason {
	Budget(String),
	FailFast,
	NeedFailed(TaskId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskEnd {
	Failed,
	NotRun(NotRunReason),
	Passed,
	Stopped,
}
