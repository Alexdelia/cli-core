use crate::TaskId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskSpec {
	pub id: TaskId,
	pub need_list: Vec<TaskId>,
	pub weight: u32,
}
