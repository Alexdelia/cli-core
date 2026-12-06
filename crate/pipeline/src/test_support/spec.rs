use crate::{TaskId, TaskSpec};

pub(crate) fn id(name: &str) -> TaskId {
	TaskId::new(name)
}

pub(crate) fn spec(name: &str, need_list: &[&str]) -> TaskSpec {
	weighted_spec(name, need_list, 1)
}

pub(crate) fn weighted_spec(name: &str, need_list: &[&str], weight: u32) -> TaskSpec {
	TaskSpec {
		id: id(name),
		need_list: need_list.iter().map(|need| id(need)).collect(),
		weight,
	}
}
