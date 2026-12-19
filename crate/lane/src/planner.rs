use std::time::Duration;

use pipeline::{DurationHistory, Estimate, TaskId};

use crate::{
	Lane, LaneId, PlannerPolicy, WorkConstraint, WorkId, WorkSource, WorkUnit, estimate_lane,
	work_weight,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
	dynamic_work_list: Vec<WorkUnit>,
	lane_plan_list: Vec<LanePlan>,
	policy: PlannerPolicy,
}

impl Plan {
	#[must_use]
	pub fn dynamic_work_list(&self) -> &[WorkUnit] {
		&self.dynamic_work_list
	}

	#[must_use]
	pub fn lane_plan_list(&self) -> &[LanePlan] {
		&self.lane_plan_list
	}

	#[must_use]
	pub const fn policy(&self) -> PlannerPolicy {
		self.policy
	}
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanePlan {
	estimate: Estimate,
	lane: Lane,
	work_unit_list: Vec<WorkUnit>,
}

impl LanePlan {
	#[must_use]
	pub const fn estimate(&self) -> Estimate {
		self.estimate
	}

	#[must_use]
	pub const fn lane(&self) -> &Lane {
		&self.lane
	}

	#[must_use]
	pub fn work_unit_list(&self) -> &[WorkUnit] {
		&self.work_unit_list
	}
}

#[derive(Debug)]
pub struct Planner {
	history: DurationHistory,
	lane_list: Vec<Lane>,
	policy: PlannerPolicy,
}

impl Planner {
	#[must_use]
	pub const fn history(&self) -> &DurationHistory {
		&self.history
	}

	#[must_use]
	pub fn lane_list(&self) -> &[Lane] {
		&self.lane_list
	}

	#[must_use]
	pub fn new(policy: PlannerPolicy, lane_list: Vec<Lane>) -> Self {
		let resolved_lane_list = if lane_list.is_empty() {
			vec![default_lane()]
		} else {
			lane_list
		};
		Self {
			history: DurationHistory::default(),
			lane_list: resolved_lane_list,
			policy,
		}
	}

	fn pack(&self, work_unit_list: Vec<WorkUnit>) -> Vec<LanePlan> {
		let mut lane_load_list = vec![0_u64; self.lane_list.len()];
		let mut assignment_list = Vec::new();
		for work_unit in work_unit_list {
			let index = self.select_lane(&work_unit, &lane_load_list);
			let weight = work_weight(&work_unit, &self.history);
			for (lane_index, lane_load) in lane_load_list.iter_mut().enumerate() {
				if lane_index == index {
					*lane_load = lane_load.saturating_add(weight);
				}
			}
			assignment_list.push((index, work_unit));
		}
		self.lane_list
			.iter()
			.enumerate()
			.map(|(lane_index, lane)| {
				let planned_work_list: Vec<WorkUnit> = assignment_list
					.iter()
					.filter(|assignment| assignment.0 == lane_index)
					.map(|assignment| assignment.1.clone())
					.collect();
				LanePlan {
					estimate: estimate_lane(&planned_work_list, &self.history),
					lane: lane.clone(),
					work_unit_list: planned_work_list,
				}
			})
			.collect()
	}

	#[must_use]
	pub fn plan(&self, work_source: &mut dyn WorkSource) -> Plan {
		let mut work_unit_list = Vec::new();
		while let Some(work_unit) = work_source.take_next() {
			work_unit_list.push(work_unit);
		}
		match self.policy {
			PlannerPolicy::Dynamic => Plan {
				dynamic_work_list: work_unit_list,
				lane_plan_list: Vec::new(),
				policy: self.policy,
			},
			PlannerPolicy::Static => Plan {
				dynamic_work_list: Vec::new(),
				lane_plan_list: self.pack(work_unit_list),
				policy: self.policy,
			},
		}
	}

	#[must_use]
	pub const fn policy(&self) -> PlannerPolicy {
		self.policy
	}

	pub fn record_actual(&mut self, work_id: &WorkId, took: Duration) {
		self.history
			.record_success(&TaskId::new(work_id.as_str()), took);
	}

	fn select_lane(&self, work_unit: &WorkUnit, lane_load_list: &[u64]) -> usize {
		let required_marker =
			work_unit
				.constraint_list()
				.iter()
				.find_map(|constraint| match constraint.clone() {
					WorkConstraint::Affinity(marker) => Some(marker),
					WorkConstraint::After(_)
					| WorkConstraint::Before(_)
					| WorkConstraint::Group(_)
					| WorkConstraint::SingleInstance(_) => None,
				});
		choose_lane(&self.lane_list, lane_load_list, required_marker.as_deref())
			.or_else(|| choose_lane(&self.lane_list, lane_load_list, None))
			.unwrap_or(0)
	}

	#[must_use]
	pub fn with_lane_count(policy: PlannerPolicy, lane_count: usize) -> Self {
		let lane_list = (0..lane_count.max(1))
			.map(|index| {
				let label = format!("lane-{index}");
				Lane::new(LaneId::new(label.clone()), label)
			})
			.collect();
		Self::new(policy, lane_list)
	}
}

fn choose_lane(
	lane_list: &[Lane],
	lane_load_list: &[u64],
	required_marker: Option<&str>,
) -> Option<usize> {
	let mut selected: Option<(usize, u64)> = None;
	for (index, (lane, lane_load)) in lane_list.iter().zip(lane_load_list).enumerate() {
		if required_marker.is_some_and(|marker| lane.marker() != marker) {
			continue;
		}
		if selected.is_none_or(|(_, best_load)| *lane_load < best_load) {
			selected = Some((index, *lane_load));
		}
	}
	selected.map(|(index, _)| index)
}

fn default_lane() -> Lane {
	Lane::new(LaneId::new("lane-0"), "lane-0")
}
