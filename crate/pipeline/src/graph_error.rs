use crate::TaskId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphError {
	Cycle(Vec<TaskId>),
	Duplicate(TaskId),
	UnknownNeed { task: TaskId, need: TaskId },
}
