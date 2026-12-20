use crate::test_support::count_payload;
use crate::test_support::{
	FakeClock, FakeExecutor, FakeGate, FakeTrace, RecordingSink, has_started, job, lane, request,
	runner, unit,
};
use crate::{
	EventPayload, LaneId, ResourceId, ResourcePool, RunId, WorkConstraint, WorkId, WorkKind,
	WorkUnit,
};
use clock::Clock;
use futures::future::join;
use pipeline::{Budget as _, MachineBudget, StopSignal};
use std::sync::Arc;

fn weighted_unit(id: &str, weight: u32) -> WorkUnit {
	WorkUnit::new(WorkId::new(id), id, WorkKind::Test, weight)
}

fn trace_lane(trace: &[FakeTrace], id: &str) -> Option<LaneId> {
	trace
		.iter()
		.find_map(|entry| match entry.clone() {
			FakeTrace::Started(work_id, lane_id) if work_id.as_str() == id => Some(lane_id),
			FakeTrace::Finished(_, _) | FakeTrace::Started(_, _) => None,
		})
		.flatten()
}

async fn affinity_control(
	first_gate: Arc<FakeGate>,
	third_gate: Arc<FakeGate>,
	executor: FakeExecutor,
	pool: ResourcePool,
) {
	first_gate.wait_entered().await;
	assert_eq!(pool.available(), 0);
	assert!(!has_started(&executor.trace(), "second"));
	assert_eq!(
		trace_lane(&executor.trace(), "first"),
		Some(LaneId::new("lane-a"))
	);
	first_gate.release();
	third_gate.wait_entered().await;
	assert_eq!(pool.available(), 0);
	assert!(!has_started(&executor.trace(), "second"));
	third_gate.release();
}

#[tokio::test]
async fn affinity_single_instance_and_resource_limits_shape_dispatch() {
	let clock = Arc::new(FakeClock::new());
	let first_gate = FakeGate::new();
	let third_gate = FakeGate::new();
	let executor = FakeExecutor::new()
		.with_gate(WorkId::new("first"), Arc::clone(&first_gate))
		.with_gate(WorkId::new("third"), Arc::clone(&third_gate));
	let pool = ResourcePool::new(ResourceId::new("slot"), 1);
	let first = unit("first")
		.with_constraint(WorkConstraint::Affinity("a".to_owned()))
		.with_constraint(WorkConstraint::SingleInstance("db".to_owned()));
	let second = unit("second")
		.with_constraint(WorkConstraint::Affinity("b".to_owned()))
		.with_constraint(WorkConstraint::SingleInstance("db".to_owned()));
	let third = unit("third")
		.with_constraint(WorkConstraint::Affinity("b".to_owned()))
		.with_resource_request(request("slot", 1));
	let root = job("root")
		.with_work_unit(first)
		.with_work_unit(second)
		.with_work_unit(third);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-constraints",
		vec![lane("lane-a", "a"), lane("lane-b", "b")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_resource_pool(pool.clone());
	let report_future = runner.run(root, stop);
	let control = affinity_control(first_gate, third_gate, executor.clone(), pool.clone());
	let (report, ()) = join(report_future, control).await;
	let trace = executor.trace();
	assert!(report.success());
	assert!(has_started(&trace, "second"));
	assert_eq!(trace_lane(&trace, "second"), Some(LaneId::new("lane-b")));
}

#[tokio::test]
async fn multi_resource_machine_budget_is_transactional_and_deadlock_free() {
	let clock = Arc::new(FakeClock::new());
	let first_gate = FakeGate::new();
	let second_gate = FakeGate::new();
	let executor = FakeExecutor::new()
		.with_gate(WorkId::new("first"), Arc::clone(&first_gate))
		.with_gate(WorkId::new("second"), Arc::clone(&second_gate));
	let lease_root = tempfile::tempdir().expect("tempdir");
	let budget = MachineBudget::open_with_clock(lease_root.path(), 2, clock.detached());
	let first_pool = ResourcePool::new(ResourceId::new("a"), 1);
	let second_pool = ResourcePool::new(ResourceId::new("b"), 1);
	let first = weighted_unit("first", 2)
		.with_resource_request(request("a", 1))
		.with_resource_request(request("b", 1));
	let second = weighted_unit("second", 1)
		.with_resource_request(request("b", 1))
		.with_resource_request(request("a", 1));
	let root = job("root").with_work_unit(first).with_work_unit(second);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-budget",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_budget(&budget)
	.with_resource_pool(first_pool.clone())
	.with_resource_pool(second_pool.clone());
	let report_future = runner.run(root, stop);
	let control = budget_control(
		first_gate,
		second_gate,
		executor.clone(),
		first_pool.clone(),
		second_pool.clone(),
	);
	let (report, ()) = join(report_future, control).await;
	assert!(report.success());
	assert_eq!(first_pool.available(), 1);
	assert_eq!(second_pool.available(), 1);
	let acquire = budget.acquire(2);
	assert!(futures::FutureExt::now_or_never(acquire).is_some());
}

async fn budget_control(
	first_gate: Arc<FakeGate>,
	second_gate: Arc<FakeGate>,
	executor: FakeExecutor,
	first_pool: ResourcePool,
	second_pool: ResourcePool,
) {
	first_gate.wait_entered().await;
	assert_eq!(first_pool.available(), 0);
	assert_eq!(second_pool.available(), 0);
	assert!(!has_started(&executor.trace(), "second"));
	first_gate.release();
	second_gate.wait_entered().await;
	assert_eq!(first_pool.available(), 0);
	assert_eq!(second_pool.available(), 0);
	second_gate.release();
}

#[tokio::test]
async fn two_concurrent_runners_share_pool_without_event_collisions() {
	let clock = Arc::new(FakeClock::new());
	let executor_one = FakeExecutor::new();
	let executor_two = FakeExecutor::new();
	let pool = ResourcePool::new(ResourceId::new("shared"), 1);
	let root_one =
		job("root-a").with_work_unit(unit("work-a").with_resource_request(request("shared", 1)));
	let root_two =
		job("root-b").with_work_unit(unit("work-b").with_resource_request(request("shared", 1)));
	let mut sink_one = RecordingSink::default();
	let mut sink_two = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch_one, stop_one) = StopSignal::pair();
	let (_stop_switch_two, stop_two) = StopSignal::pair();
	let mut runner_one = runner(
		"run-a",
		vec![lane("lane-a", "lane-a")],
		&executor_one,
		clock_ref,
		&mut sink_one,
	)
	.with_resource_pool(pool.clone());
	let mut runner_two = runner(
		"run-b",
		vec![lane("lane-b", "lane-b")],
		&executor_two,
		clock_ref,
		&mut sink_two,
	)
	.with_resource_pool(pool.clone());
	let (report_one, report_two) = join(
		runner_one.run(root_one, stop_one),
		runner_two.run(root_two, stop_two),
	)
	.await;
	assert!(report_one.success());
	assert!(report_two.success());
	assert_eq!(pool.available(), 1);
	assert_sink_events(&sink_one, "run-a");
	assert_sink_events(&sink_two, "run-b");
}

fn assert_sink_events(sink: &RecordingSink, run_id: &str) {
	for (index, event) in sink.event_list().iter().enumerate() {
		assert_eq!(event.sequence(), u64::try_from(index).expect("sequence"));
		assert_eq!(event.run_id(), &RunId::new(run_id));
	}
	assert_eq!(finished_work_count(sink), 1);
}

fn finished_work_count(sink: &RecordingSink) -> usize {
	count_payload(sink.event_list(), |payload| {
		matches!(
			payload,
			EventPayload::WorkFinished {
				job_id: _ignored_job_id,
				outcome: _ignored_outcome,
				took: _ignored_took,
				work_id: _ignored_work_id
			}
		)
	})
}
