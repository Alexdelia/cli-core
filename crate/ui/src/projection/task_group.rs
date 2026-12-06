use std::collections::HashSet;

use jiff::Timestamp;

use crate::event::{Event, Record, TaskId};

const GROUP_SEPARATOR: char = '-';

#[derive(Clone, Debug)]
pub struct TaskGroup {
	label_prefix: String,
	member_set: HashSet<TaskId>,
	started: Timestamp,
}

impl TaskGroup {
	pub fn admits(&mut self, record: &Record) -> bool {
		let Some(id) = record.task else {
			return false;
		};
		if let Event::TaskStarted {
			command: _command,
			invocation: _invocation,
			label,
			transform: _transform,
		} = record.event.clone()
			&& record.at >= self.started
			&& in_group(label.as_str(), &self.label_prefix)
		{
			let _added = self.member_set.insert(id);
		}
		self.member_set.contains(&id)
	}

	#[must_use]
	pub fn new(label_prefix: &str, started: Timestamp) -> Self {
		Self {
			label_prefix: label_prefix.to_owned(),
			member_set: HashSet::new(),
			started,
		}
	}
}

fn in_group(label: &str, prefix: &str) -> bool {
	label
		.strip_prefix(prefix)
		.is_some_and(|rest| rest.is_empty() || rest.starts_with(GROUP_SEPARATOR))
}
