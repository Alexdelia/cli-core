use std::collections::BTreeMap;

use crate::scheduler::job_state::{JobPhase, WorkKey, WorkPhase, WorkRuntime};
use crate::scheduler::runner::Scheduler;
use crate::{JobSpec, WorkConstraint, WorkId, WorkUnit};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PrerequisiteStatus {
	Blocked,
	Ready,
	Waiting,
}

pub(crate) fn build_prerequisite_map(
	key_map: &BTreeMap<WorkId, WorkKey>,
	entry_list: &[(WorkKey, WorkUnit)],
) -> BTreeMap<WorkKey, Vec<WorkKey>> {
	let mut prerequisite_map: BTreeMap<WorkKey, Vec<WorkKey>> = BTreeMap::new();
	for entry in entry_list {
		let entry_key = &entry.0;
		let entry_unit = &entry.1;
		for work_constraint in entry_unit.constraint_list() {
			match work_constraint.clone() {
				WorkConstraint::After(other_id) => {
					if let Some(other_key) = key_map.get(&other_id) {
						prerequisite_map
							.entry(entry_key.clone())
							.or_default()
							.push(other_key.clone());
					}
				}
				WorkConstraint::Before(other_id) => {
					if let Some(other_key) = key_map.get(&other_id) {
						prerequisite_map
							.entry(other_key.clone())
							.or_default()
							.push(entry_key.clone());
					}
				}
				WorkConstraint::Affinity(_)
				| WorkConstraint::Group(_)
				| WorkConstraint::SingleInstance(_) => {}
			}
		}
	}
	for prerequisite_list in prerequisite_map.values_mut() {
		prerequisite_list.sort();
		prerequisite_list.dedup();
	}
	prerequisite_map
}

pub(crate) fn collect_work(
	spec: &JobSpec,
	key_map: &mut BTreeMap<WorkId, WorkKey>,
	entry_list: &mut Vec<(WorkKey, WorkUnit)>,
) {
	let job_id = spec.id().clone();
	for unit in spec.work_unit_list() {
		let work_key = WorkKey::new(job_id.clone(), unit.id().clone());
		drop(key_map.insert(unit.id().clone(), work_key.clone()));
		entry_list.push((work_key, unit.clone()));
	}
	for child_spec in spec.child_job_list() {
		collect_work(child_spec, key_map, entry_list);
	}
}

pub(crate) fn constraint_blocked(scheduler: &Scheduler<'_>, unit: &WorkUnit) -> bool {
	for job in scheduler.job_map.values() {
		if job.phase != JobPhase::RunningWork {
			continue;
		}
		for other_work in &job.work_runtime_list {
			if !matches!(other_work.phase, WorkPhase::Acquiring | WorkPhase::Running) {
				continue;
			}
			if units_conflict(unit, &other_work.unit) {
				return true;
			}
		}
	}
	false
}

pub(crate) fn prerequisite_status(scheduler: &Scheduler<'_>, key: &WorkKey) -> PrerequisiteStatus {
	let Some(prerequisite_list) = scheduler.prerequisite_map.get(key) else {
		return PrerequisiteStatus::Ready;
	};
	for prerequisite in prerequisite_list {
		let outcome_ref = scheduler
			.job_map
			.get(&prerequisite.job_id)
			.and_then(|job| find_work(&job.work_runtime_list, &prerequisite.work_id))
			.and_then(|work| work.outcome.as_ref());
		match outcome_ref {
			None => return PrerequisiteStatus::Waiting,
			Some(outcome) if !outcome.success() => {
				return PrerequisiteStatus::Blocked;
			}
			Some(_) => {}
		}
	}
	PrerequisiteStatus::Ready
}

fn find_work<'work>(
	work_runtime_list: &'work [WorkRuntime],
	work_id: &WorkId,
) -> Option<&'work WorkRuntime> {
	work_runtime_list
		.iter()
		.find(|work| work.unit.id() == work_id)
}

fn same_named_constraint(left: &WorkUnit, right: &WorkUnit, is_group: bool) -> bool {
	left.constraint_list().iter().any(|left_constraint| {
		let name = match left_constraint.clone() {
			WorkConstraint::Group(name) if is_group => name,
			WorkConstraint::SingleInstance(name) if !is_group => name,
			WorkConstraint::Affinity(_)
			| WorkConstraint::After(_)
			| WorkConstraint::Before(_)
			| WorkConstraint::Group(_)
			| WorkConstraint::SingleInstance(_) => return false,
		};
		right
			.constraint_list()
			.iter()
			.any(|right_constraint| match right_constraint.clone() {
				WorkConstraint::Group(other_name) if is_group => other_name == name,
				WorkConstraint::SingleInstance(other_name) if !is_group => other_name == name,
				WorkConstraint::Affinity(_)
				| WorkConstraint::After(_)
				| WorkConstraint::Before(_)
				| WorkConstraint::Group(_)
				| WorkConstraint::SingleInstance(_) => false,
			})
	})
}

fn units_conflict(left: &WorkUnit, right: &WorkUnit) -> bool {
	same_named_constraint(left, right, true) || same_named_constraint(left, right, false)
}
