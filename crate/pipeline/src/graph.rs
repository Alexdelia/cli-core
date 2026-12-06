use std::collections::BTreeSet;

use crate::{GraphError, TaskId, TaskSpec};

#[derive(Debug)]
pub struct Graph {
	spec_list: Vec<TaskSpec>,
}

impl Graph {
	pub fn new(spec_list: Vec<TaskSpec>) -> Result<Self, GraphError> {
		let known = known_id_set(&spec_list)?;
		refuse_unknown_need(&spec_list, &known)?;
		topological_order(spec_list).map(|ordered| Self { spec_list: ordered })
	}

	#[must_use]
	pub fn spec_list(&self) -> &[TaskSpec] {
		&self.spec_list
	}
}

fn known_id_set(spec_list: &[TaskSpec]) -> Result<BTreeSet<TaskId>, GraphError> {
	let mut known = BTreeSet::new();
	for spec in spec_list {
		if !known.insert(spec.id.clone()) {
			return Err(GraphError::Duplicate(spec.id.clone()));
		}
	}
	Ok(known)
}

fn refuse_unknown_need(spec_list: &[TaskSpec], known: &BTreeSet<TaskId>) -> Result<(), GraphError> {
	let unknown = spec_list.iter().find_map(|spec| {
		spec.need_list
			.iter()
			.find(|need| !known.contains(need))
			.map(|need| GraphError::UnknownNeed {
				task: spec.id.clone(),
				need: need.clone(),
			})
	});
	unknown.map_or(Ok(()), Err)
}

fn topological_order(spec_list: Vec<TaskSpec>) -> Result<Vec<TaskSpec>, GraphError> {
	let mut placed_id = BTreeSet::new();
	let mut ordered = Vec::new();
	let mut remaining = spec_list;
	while !remaining.is_empty() {
		let (ready, blocked): (Vec<TaskSpec>, Vec<TaskSpec>) = remaining
			.into_iter()
			.partition(|spec| spec.need_list.iter().all(|need| placed_id.contains(need)));
		if ready.is_empty() {
			return Err(cycle(blocked));
		}
		placed_id.extend(ready.iter().map(|spec| spec.id.clone()));
		ordered.extend(ready);
		remaining = blocked;
	}
	Ok(ordered)
}

fn cycle(blocked: Vec<TaskSpec>) -> GraphError {
	let mut id_list: Vec<TaskId> = blocked.into_iter().map(|spec| spec.id).collect();
	id_list.sort();
	GraphError::Cycle(id_list)
}
