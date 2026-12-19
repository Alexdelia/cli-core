use std::collections::VecDeque;

use crate::WorkUnit;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkSourceKind {
	Dynamic,
	Static,
}

pub trait WorkSource {
	fn completed(&self) -> usize;

	fn kind(&self) -> WorkSourceKind;

	fn known_total(&self) -> usize;

	fn record_completed(&mut self);

	fn remaining(&self) -> usize;

	fn take_next(&mut self) -> Option<WorkUnit>;
}

#[derive(Debug)]
struct WorkQueue {
	completed: usize,
	known_total: usize,
	work_unit_list: VecDeque<WorkUnit>,
}

impl WorkQueue {
	fn new(work_unit_list: Vec<WorkUnit>) -> Self {
		let known_total = work_unit_list.len();
		Self {
			completed: 0,
			known_total,
			work_unit_list: VecDeque::from(work_unit_list),
		}
	}

	fn push(&mut self, work_unit: WorkUnit) {
		self.known_total = self.known_total.saturating_add(1);
		self.work_unit_list.push_back(work_unit);
	}

	fn record_completed(&mut self) {
		self.completed = self.completed.saturating_add(1).min(self.known_total);
	}

	fn take_next(&mut self) -> Option<WorkUnit> {
		self.work_unit_list.pop_front()
	}
}

#[derive(Debug)]
pub struct StaticWorkSource {
	queue: WorkQueue,
}

impl StaticWorkSource {
	#[must_use]
	pub fn new(work_unit_list: Vec<WorkUnit>) -> Self {
		Self {
			queue: WorkQueue::new(work_unit_list),
		}
	}
}

impl WorkSource for StaticWorkSource {
	fn completed(&self) -> usize {
		self.queue.completed
	}

	fn kind(&self) -> WorkSourceKind {
		WorkSourceKind::Static
	}

	fn known_total(&self) -> usize {
		self.queue.known_total
	}

	fn record_completed(&mut self) {
		self.queue.record_completed();
	}

	fn remaining(&self) -> usize {
		self.queue.work_unit_list.len()
	}

	fn take_next(&mut self) -> Option<WorkUnit> {
		self.queue.take_next()
	}
}

#[derive(Debug)]
pub struct DynamicWorkSource {
	queue: WorkQueue,
}

impl DynamicWorkSource {
	#[must_use]
	pub fn new(work_unit_list: Vec<WorkUnit>) -> Self {
		Self {
			queue: WorkQueue::new(work_unit_list),
		}
	}

	pub fn push(&mut self, work_unit: WorkUnit) {
		self.queue.push(work_unit);
	}
}

impl WorkSource for DynamicWorkSource {
	fn completed(&self) -> usize {
		self.queue.completed
	}

	fn kind(&self) -> WorkSourceKind {
		WorkSourceKind::Dynamic
	}

	fn known_total(&self) -> usize {
		self.queue.known_total
	}

	fn record_completed(&mut self) {
		self.queue.record_completed();
	}

	fn remaining(&self) -> usize {
		self.queue.work_unit_list.len()
	}

	fn take_next(&mut self) -> Option<WorkUnit> {
		self.queue.take_next()
	}
}
