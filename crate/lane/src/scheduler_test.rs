use std::sync::Arc;
use std::time::Duration;

use clock::Clock;
use futures::future::join;
use pipeline::{Budget as _, FailPolicy, MachineBudget, StopSignal, TaskId};

use crate::test_support::{
	FakeClock, FakeExecutor, FakeGate, FakeReadinessProbe, FakeTrace, RecordingSink,
};

use crate::{
	Event, EventPayload, Job, JobId, JobSpec, Lane, LaneId, NoopSessionHook, Progress,
	ReleasePoint, ReleaseStage, ResourceId, ResourcePool, ResourceRequest, RunId, Runner,
	WorkConstraint, WorkExecutor, WorkId, WorkKind, WorkOutcome, WorkUnit,
};

static NOOP_HOOK: NoopSessionHook = NoopSessionHook;

fn runner<'run>(
	run_id: &str,
	lane_list: Vec<Lane>,
	executor: &'run dyn WorkExecutor,
	clock: &'run dyn Clock,
	sink: &'run mut RecordingSink,
) -> Runner<'run> {
	Runner::new(
		RunId::new(run_id),
		lane_list,
		executor,
		clock,
		&NOOP_HOOK,
		sink,
	)
}

fn lane(id: &str, marker: &str) -> Lane {
	Lane::new(LaneId::new(id), marker)
}

fn job(id: &str) -> JobSpec {
	JobSpec::new(Job::new(JobId::new(id), id))
}

fn unit(id: &str) -> WorkUnit {
	WorkUnit::new(WorkId::new(id), id, WorkKind::Test, 1)
}

fn weighted_unit(id: &str, weight: u32) -> WorkUnit {
	WorkUnit::new(WorkId::new(id), id, WorkKind::Test, weight)
}

fn request(id: &str, amount: u32) -> ResourceRequest {
	ResourceRequest::new(ResourceId::new(id), amount)
}

fn has_started(trace: &[FakeTrace], id: &str) -> bool {
	trace
		.iter()
		.any(|entry| matches!(entry, FakeTrace::Started(work_id, _) if work_id.as_str() == id))
}

fn has_finished(trace: &[FakeTrace], id: &str) -> bool {
	trace
		.iter()
		.any(|entry| matches!(entry, FakeTrace::Finished(work_id, _) if work_id.as_str() == id))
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

fn count_payload(event_list: &[Event], predicate: impl Fn(&EventPayload) -> bool) -> usize {
	event_list
		.iter()
		.filter(|event| predicate(event.payload()))
		.count()
}

fn payload_position(sink: &RecordingSink, predicate: impl Fn(&EventPayload) -> bool) -> usize {
	sink.event_list()
		.iter()
		.position(|event| predicate(event.payload()))
		.expect("event")
}

fn progress_snapshot(sink: &RecordingSink, finished_count: usize) -> Option<Progress> {
	sink.payload_list().into_iter().find_map(|payload| {
		if let EventPayload::Progress { progress } = EventPayload::clone(payload) {
			(progress.finished() == finished_count).then_some(progress)
		} else {
			None
		}
	})
}

fn summary_snapshot(sink: &RecordingSink) -> Option<Progress> {
	sink.payload_list().into_iter().find_map(|payload| {
		if let EventPayload::Summary { progress } = EventPayload::clone(payload) {
			Some(progress)
		} else {
			None
		}
	})
}

async fn nested_control(
	drive_gate: Arc<FakeGate>,
	ocr_gate: Arc<FakeGate>,
	next_gate: Arc<FakeGate>,
	executor: FakeExecutor,
	pool: ResourcePool,
) {
	drive_gate.wait_entered().await;
	assert_eq!(pool.available(), 0);
	assert!(!has_started(&executor.trace(), "next"));
	drive_gate.release();
	join(ocr_gate.wait_entered(), next_gate.wait_entered()).await;
	assert_eq!(pool.available(), 1);
	assert!(has_started(&executor.trace(), "ocr"));
	assert!(has_started(&executor.trace(), "next"));
	assert!(!has_finished(&executor.trace(), "ocr"));
	ocr_gate.release();
	next_gate.release();
}

#[tokio::test]
async fn nested_early_lane_and_resource_release_lets_next_job_overlap_child() {
	let clock = Arc::new(FakeClock::new());
	let drive_gate = FakeGate::new();
	let ocr_gate = FakeGate::new();
	let next_gate = FakeGate::new();
	let executor = FakeExecutor::new()
		.with_gate(WorkId::new("drive"), Arc::clone(&drive_gate))
		.with_gate(WorkId::new("ocr"), Arc::clone(&ocr_gate))
		.with_gate(WorkId::new("next"), Arc::clone(&next_gate));
	let database = ResourceId::new("database");
	let pool = ResourcePool::new(database.clone(), 1);
	let ocr = job("ocr").without_lane().with_work_unit(unit("ocr"));
	let first = job("first")
		.with_work_unit(unit("drive"))
		.with_resource_request(request("database", 1))
		.with_release_point(ReleasePoint::at(ReleaseStage::BeforeChildJob))
		.with_release_point(ReleasePoint::resource(
			ReleaseStage::BeforeChildJob,
			database,
		))
		.with_child_job(ocr);
	let second = job("second").with_work_unit(unit("next"));
	let root = job("root").with_child_job(first).with_child_job(second);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-1",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_resource_pool(pool.clone());
	let report_future = runner.run(root, stop);
	let control = nested_control(
		drive_gate,
		ocr_gate,
		next_gate,
		executor.clone(),
		pool.clone(),
	);
	let (report, ()) = join(report_future, control).await;
	assert!(report.success());
	assert_eq!(report.passed_count(), 3);
	assert_eq!(pool.available(), 1);
	assert_event_stream(&sink);
}

fn assert_event_stream(sink: &RecordingSink) {
	let event_list = sink.event_list();
	assert!(event_list.len() > 5);
	for (index, event) in event_list.iter().enumerate() {
		assert_eq!(
			event.sequence(),
			u64::try_from(index).expect("sequence index")
		);
		assert_eq!(event.run_id(), &RunId::new("run-1"));
	}
	assert_lane_event_counts(event_list);
}

fn assert_lane_event_counts(event_list: &[Event]) {
	let acquired = count_payload(event_list, |payload| {
		matches!(
			payload,
			EventPayload::LaneAcquired {
				job_id: _ignored_job_id,
				lane_id: _ignored_lane_id,
				work_id: _ignored_work_id
			}
		)
	});
	let released = count_payload(event_list, |payload| {
		matches!(
			payload,
			EventPayload::LaneReleased {
				job_id: _ignored_job_id,
				lane_id: _ignored_lane_id,
				work_id: _ignored_work_id
			}
		)
	});
	assert!(acquired >= 2);
	assert!(released >= 2);
}

#[tokio::test]
async fn readiness_waits_only_dependants_and_releases_after_probe() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let probe = FakeReadinessProbe::new();
	let waiting_unit = unit("waiting").with_readiness(crate::Readiness::waiting("database ready"));
	let ready_unit = unit("independent");
	let root = job("root")
		.with_work_unit(waiting_unit)
		.with_work_unit(ready_unit);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-readiness",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_readiness_probe(&probe);
	let report_future = runner.run(root, stop);
	let probe_control = probe.clone();
	let executor_control = executor.clone();
	let control = async move {
		probe_control.wait_entered("database ready").await;
		assert!(has_finished(&executor_control.trace(), "independent"));
		assert!(!has_started(&executor_control.trace(), "waiting"));
		probe_control.release("database ready");
	};
	let (report, ()) = join(report_future, control).await;
	assert!(report.success());
	assert_eq!(report.passed_count(), 2);
	assert!(has_finished(&executor.trace(), "waiting"));
	assert_eq!(wait_started_count(&sink), 1);
	assert_eq!(readiness_event_count(&sink), 1);
}

fn wait_started_count(sink: &RecordingSink) -> usize {
	count_payload(sink.event_list(), |payload| {
		matches!(
			payload,
			EventPayload::WaitStarted {
				job_id: _ignored_job_id,
				readiness: _ignored_readiness
			}
		)
	})
}

fn readiness_event_count(sink: &RecordingSink) -> usize {
	count_payload(sink.event_list(), |payload| {
		matches!(
			payload,
			EventPayload::Readiness {
				job_id: _ignored_job_id,
				readiness: _ignored_readiness
			}
		)
	})
}

#[tokio::test]
async fn readiness_timeout_cleans_up_without_starting_work() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let probe = FakeReadinessProbe::new();
	let root = job("root")
		.with_work_unit(unit("waiting").with_readiness(crate::Readiness::waiting("slow")));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-timeout",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_readiness_probe(&probe)
	.with_timeout(Duration::from_secs(5));
	let report_future = runner.run(root, stop);
	let clock_control = Arc::clone(&clock);
	let probe_control = probe.clone();
	let control = async move {
		probe_control.wait_entered("slow").await;
		clock_control.advance(Duration::from_secs(5));
	};
	let (report, ()) = join(report_future, control).await;
	assert!(!report.success());
	assert_eq!(
		report.work_report_list()[0].outcome(),
		&WorkOutcome::TimedOut
	);
	assert!(!has_started(&executor.trace(), "waiting"));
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

#[tokio::test]
async fn keep_going_runs_remaining_and_reports_failure() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new()
		.with_outcome(WorkId::new("fail"), WorkOutcome::Failed)
		.with_outcome(WorkId::new("pass"), WorkOutcome::Passed);
	let root = job("root")
		.with_work_unit(unit("fail"))
		.with_work_unit(unit("pass"));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-keep-going",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_fail_policy(FailPolicy::KeepGoing);
	let report = runner.run(root, stop).await;
	assert!(!report.success());
	assert_eq!(report.failed_count(), 1);
	assert_eq!(report.passed_count(), 1);
	assert!(has_finished(&executor.trace(), "fail"));
	assert!(has_finished(&executor.trace(), "pass"));
}

#[tokio::test]
async fn fail_fast_skips_dependants_and_keep_going_policy_is_configurable() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new().with_outcome(WorkId::new("first"), WorkOutcome::Failed);
	let pool = ResourcePool::new(ResourceId::new("slot"), 1);
	let first = unit("first");
	let second = unit("second").with_constraint(WorkConstraint::After(WorkId::new("first")));
	let root = job("root")
		.with_work_unit(first)
		.with_work_unit(second)
		.with_resource_request(request("slot", 1));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-fail-fast",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_resource_pool(pool.clone())
	.with_fail_policy(FailPolicy::Fast {
		finish_within: Duration::ZERO,
	});
	let report = runner.run(root, stop).await;
	assert!(!report.success());
	assert_eq!(report.work_report_list()[0].outcome(), &WorkOutcome::Failed);
	assert_eq!(
		report.work_report_list()[1].outcome(),
		&WorkOutcome::Skipped
	);
	assert!(!has_started(&executor.trace(), "second"));
	assert_eq!(pool.available(), 1);
}

#[tokio::test]
async fn timeout_releases_resources_without_finishing_work() {
	let clock = Arc::new(FakeClock::new());
	let timeout_gate = FakeGate::new();
	let executor = FakeExecutor::new().with_gate(WorkId::new("slow"), Arc::clone(&timeout_gate));
	let pool = ResourcePool::new(ResourceId::new("slot"), 1);
	let root =
		job("timeout-root").with_work_unit(unit("slow").with_resource_request(request("slot", 1)));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-timeout-work",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_resource_pool(pool.clone())
	.with_timeout(Duration::from_secs(2));
	let report_future = runner.run(root, stop);
	let clock_control = Arc::clone(&clock);
	let pool_control = pool.clone();
	let control = async move {
		timeout_gate.wait_entered().await;
		assert_eq!(pool_control.available(), 0);
		clock_control.advance(Duration::from_secs(2));
	};
	let (report, ()) = join(report_future, control).await;
	assert_eq!(
		report.work_report_list()[0].outcome(),
		&WorkOutcome::TimedOut
	);
	assert_eq!(pool.available(), 1);
	assert!(!has_finished(&executor.trace(), "slow"));
}

#[tokio::test]
async fn crash_reports_error_and_releases_resources() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new().with_outcome(
		WorkId::new("crash"),
		WorkOutcome::Crashed("boom".to_owned()),
	);
	let pool = ResourcePool::new(ResourceId::new("slot"), 1);
	let root =
		job("crash-root").with_work_unit(unit("crash").with_resource_request(request("slot", 1)));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-crash",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_resource_pool(pool.clone());
	let report = runner.run(root, stop).await;
	assert_eq!(
		report.work_report_list()[0].outcome(),
		&WorkOutcome::Crashed("boom".to_owned())
	);
	assert_eq!(pool.available(), 1);
	assert!(sink.event_list().iter().any(|event| matches!(
		event.payload(),
		EventPayload::Error { message } if message.contains("boom")
	)));
}

#[tokio::test]
async fn readiness_failure_fails_work_without_starting_it() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let probe = FakeReadinessProbe::new();
	probe.fail("broken", "no service");
	let readiness_root = job("readiness-root")
		.with_work_unit(unit("gated").with_readiness(crate::Readiness::waiting("broken")));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-readiness-fail",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_readiness_probe(&probe);
	let report = runner.run(readiness_root, stop).await;
	assert_eq!(report.work_report_list()[0].outcome(), &WorkOutcome::Failed);
	assert!(!has_started(&executor.trace(), "gated"));
}

#[tokio::test]
async fn stop_signal_cancels_active_work_and_skips_pending_work() {
	let clock = Arc::new(FakeClock::new());
	let active_gate = FakeGate::new();
	let executor = FakeExecutor::new().with_gate(WorkId::new("active"), Arc::clone(&active_gate));
	let pool = ResourcePool::new(ResourceId::new("slot"), 1);
	let active = unit("active").with_resource_request(request("slot", 1));
	let pending = unit("pending").with_constraint(WorkConstraint::After(WorkId::new("active")));
	let root = job("root").with_work_unit(active).with_work_unit(pending);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-cancel",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_resource_pool(pool.clone());
	let report_future = runner.run(root, stop);
	let pool_control = pool.clone();
	let control = async move {
		active_gate.wait_entered().await;
		assert_eq!(pool_control.available(), 0);
		stop_switch.stop();
	};
	let (report, ()) = join(report_future, control).await;
	assert!(report.cancelled());
	assert!(!report.success());
	assert_eq!(
		report.work_report_list()[0].outcome(),
		&WorkOutcome::Cancelled
	);
	assert_eq!(
		report.work_report_list()[1].outcome(),
		&WorkOutcome::Skipped
	);
	assert_eq!(pool.available(), 1);
	assert!(!has_started(&executor.trace(), "pending"));
}

async fn progress_control(clock: Arc<FakeClock>, a_gate: Arc<FakeGate>, b_gate: Arc<FakeGate>) {
	a_gate.wait_entered().await;
	clock.advance(Duration::from_secs(2));
	a_gate.release();
	b_gate.wait_entered().await;
	clock.advance(Duration::from_secs(2));
	b_gate.release();
}

#[tokio::test]
async fn progress_rate_eta_history_and_events_are_deterministic() {
	let clock = Arc::new(FakeClock::new());
	let a_gate = FakeGate::new();
	let b_gate = FakeGate::new();
	let executor = FakeExecutor::new()
		.with_gate(WorkId::new("a"), Arc::clone(&a_gate))
		.with_gate(WorkId::new("b"), Arc::clone(&b_gate));
	let root = job("root")
		.with_work_unit(unit("a").with_estimated_duration(Duration::from_secs(2)))
		.with_work_unit(unit("b").with_estimated_duration(Duration::from_secs(2)));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-progress",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_rate_unit("tests/s");
	let report_future = runner.run(root, stop);
	let control = progress_control(Arc::clone(&clock), a_gate, b_gate);
	let (report, ()) = join(report_future, control).await;
	assert!(report.success());
	assert_eq!(report.took(), Duration::from_secs(4));
	assert_eq!(
		runner.history().typical(&TaskId::new("a")),
		Some(Duration::from_secs(2))
	);
	assert_eq!(
		runner.history().typical(&TaskId::new("b")),
		Some(Duration::from_secs(2))
	);
	assert_progress_values(&sink);
	assert_event_ordering_and_round_trip(&sink);
}

fn assert_progress_values(sink: &RecordingSink) {
	let progress_after_first = progress_snapshot(sink, 1).expect("progress after first work");
	assert_eq!(progress_after_first.total(), 2);
	assert_eq!(progress_after_first.eta(), Some(Duration::from_secs(2)));
	let rate = progress_after_first.rate().expect("rate after first work");
	assert!((rate.value() - 0.5).abs() < 1e-9_f64);
	assert_eq!(rate.unit(), "tests/s");
	let summary = summary_snapshot(sink).expect("summary event");
	assert_eq!(summary.finished(), 2);
	assert_eq!(summary.failed(), 0);
	assert_eq!(summary.eta(), Some(Duration::ZERO));
}

fn assert_event_ordering_and_round_trip(sink: &RecordingSink) {
	for event in sink.event_list() {
		let json = serde_json::to_string(event).expect("serialize event");
		let decoded: Event = serde_json::from_str(&json).expect("deserialize event");
		assert_eq!(&decoded, event);
	}
	let start_a = payload_position(sink, |payload| {
		matches!(
			payload,
			EventPayload::WorkStarted {
				job_id: _ignored_job_id,
				lane_id: _ignored_lane_id,
				work_id
			} if work_id.as_str() == "a"
		)
	});
	let finish_a = payload_position(sink, |payload| {
		matches!(
			payload,
			EventPayload::WorkFinished {
				job_id: _ignored_job_id,
				outcome: _ignored_outcome,
				took: _ignored_took,
				work_id
			} if work_id.as_str() == "a"
		)
	});
	let start_b = payload_position(sink, |payload| {
		matches!(
			payload,
			EventPayload::WorkStarted {
				job_id: _ignored_job_id,
				lane_id: _ignored_lane_id,
				work_id
			} if work_id.as_str() == "b"
		)
	});
	let finish_b = payload_position(sink, |payload| {
		matches!(
			payload,
			EventPayload::WorkFinished {
				job_id: _ignored_job_id,
				outcome: _ignored_outcome,
				took: _ignored_took,
				work_id
			} if work_id.as_str() == "b"
		)
	});
	assert!(start_a < finish_a && finish_a < start_b && start_b < finish_b);
}
