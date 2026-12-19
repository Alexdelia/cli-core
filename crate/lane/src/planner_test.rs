use std::time::Duration;

use crate::{
	DynamicWorkSource, Lane, LaneId, Planner, PlannerPolicy, StaticWorkSource, WorkConstraint,
	WorkId, WorkKind, WorkSource as _, WorkUnit, estimate_work,
};

fn unit(id: &str, weight: u32, millis: u64) -> WorkUnit {
	WorkUnit::new(WorkId::new(id), id, WorkKind::Test, weight)
		.with_estimated_duration(Duration::from_millis(millis))
}

fn ids(unit_list: &[WorkUnit]) -> Vec<&str> {
	unit_list.iter().map(|unit| unit.id().as_str()).collect()
}

#[test]
fn static_packing_balances_weight_and_reports_lane_estimates() {
	let planner = Planner::with_lane_count(PlannerPolicy::Static, 2);
	let mut source = StaticWorkSource::new(vec![
		unit("a", 4, 4000),
		unit("b", 3, 3000),
		unit("c", 2, 2000),
		unit("d", 1, 1000),
	]);
	let plan = planner.plan(&mut source);
	assert_eq!(source.remaining(), 0);
	let lane_plan_list = plan.lane_plan_list();
	assert_eq!(lane_plan_list.len(), 2);
	assert_eq!(ids(lane_plan_list[0].work_unit_list()), ["a", "d"]);
	assert_eq!(ids(lane_plan_list[1].work_unit_list()), ["b", "c"]);
	assert_eq!(
		lane_plan_list[0].estimate(),
		pipeline::Estimate::Remaining(Duration::from_secs(5))
	);
}

#[test]
fn planner_uses_recorded_history_for_static_packing() {
	let mut planner = Planner::with_lane_count(PlannerPolicy::Static, 2);
	let unit_list = vec![unit("a", 1, 1000), unit("b", 1, 1000), unit("c", 1, 1000)];
	let first = planner.plan(&mut StaticWorkSource::new(unit_list.clone()));
	assert_eq!(ids(first.lane_plan_list()[0].work_unit_list()), ["a", "c"]);
	assert_eq!(ids(first.lane_plan_list()[1].work_unit_list()), ["b"]);

	assert_eq!(
		estimate_work(&unit("probe", 1, 1500), planner.history()),
		pipeline::Estimate::Remaining(Duration::from_millis(1500))
	);
	planner.record_actual(&WorkId::new("a"), Duration::from_secs(10));
	let second = planner.plan(&mut StaticWorkSource::new(unit_list));
	assert_eq!(ids(second.lane_plan_list()[0].work_unit_list()), ["a"]);
	assert_eq!(ids(second.lane_plan_list()[1].work_unit_list()), ["b", "c"]);
}

#[test]
fn dynamic_policy_passes_units_through_in_source_order() {
	let planner = Planner::with_lane_count(PlannerPolicy::Dynamic, 2);
	let mut source = DynamicWorkSource::new(vec![
		unit("a", 1, 1000),
		unit("b", 1, 1000),
		unit("c", 1, 1000),
	]);
	let plan = planner.plan(&mut source);
	assert_eq!(source.remaining(), 0);
	assert_eq!(plan.lane_plan_list().len(), 0);
	assert_eq!(ids(plan.dynamic_work_list()), ["a", "b", "c"]);
	assert_eq!(plan.policy(), PlannerPolicy::Dynamic);
}

#[test]
fn a_planner_without_lanes_plans_on_a_default_lane() {
	let planner = Planner::new(PlannerPolicy::Static, Vec::new());
	assert_eq!(planner.policy(), PlannerPolicy::Static);
	assert_eq!(
		planner.lane_list(),
		[Lane::new(LaneId::new("lane-0"), "lane-0")]
	);
	let plan = planner.plan(&mut StaticWorkSource::new(vec![unit("a", 1, 1000)]));
	assert_eq!(plan.lane_plan_list()[0].lane(), &planner.lane_list()[0]);
	assert_eq!(ids(plan.lane_plan_list()[0].work_unit_list()), ["a"]);
}

#[test]
fn static_packing_honours_affinity_and_falls_back_when_no_lane_matches() {
	let planner = Planner::new(
		PlannerPolicy::Static,
		vec![
			Lane::new(LaneId::new("cpu"), "cpu"),
			Lane::new(LaneId::new("gpu"), "gpu"),
		],
	);
	let mut source = StaticWorkSource::new(vec![
		unit("first", 1, 1000).with_constraint(WorkConstraint::After(WorkId::new("none"))),
		unit("render", 1, 1000).with_constraint(WorkConstraint::Affinity("gpu".into())),
		unit("train", 1, 1000).with_constraint(WorkConstraint::Affinity("tpu".into())),
	]);
	let plan = planner.plan(&mut source);
	assert_eq!(
		ids(plan.lane_plan_list()[0].work_unit_list()),
		["first", "train"]
	);
	assert_eq!(ids(plan.lane_plan_list()[1].work_unit_list()), ["render"]);
}
