use crate::test_support::has_finished;
use crate::test_support::{
	FakeClock, FakeExecutor, FakeGate, RecordingSink, has_started, job, lane, request, runner, unit,
};
use crate::{EventPayload, ResourceId, ResourcePool, WorkConstraint, WorkId, WorkOutcome};
use clock::Clock;
use futures::future::join;
use pipeline::{FailPolicy, StopSignal};
use std::sync::Arc;
use std::time::Duration;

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
