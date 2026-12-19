use std::sync::Arc;
use std::time::Duration;

use clock::Clock;
use pipeline::{FailPolicy, StopSignal};

use crate::test_support::{
	FakeClock, FakeExecutor, RecordingSink, RefusingBudget, has_started, job, lane, request,
	runner, unit,
};
use crate::{EventPayload, ResourceId, ResourcePool, WorkId, WorkOutcome};

fn has_error(sink: &RecordingSink, fragment: &str) -> bool {
	sink.payload_list().into_iter().any(
		|payload| matches!(payload, EventPayload::Error { message } if message.contains(fragment)),
	)
}

#[tokio::test]
async fn a_job_asking_an_unknown_pool_fails_and_skips_its_work() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root")
		.with_work_unit(unit("a"))
		.with_resource_request(request("missing", 1));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-job-refused",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert!(!report.success());
	assert_eq!(
		report.work_report_list()[0].outcome(),
		&WorkOutcome::Skipped
	);
	assert!(!has_started(&executor.trace(), "a"));
	assert!(has_error(
		&sink,
		"job root resource refusal: unknown resource `missing`"
	));
}

#[tokio::test]
async fn a_refused_job_under_fail_fast_skips_its_sibling() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root")
		.with_child_job(
			job("first")
				.with_work_unit(unit("a"))
				.with_resource_request(request("missing", 1)),
		)
		.with_child_job(job("second").with_work_unit(unit("b")));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-job-refused-fast",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_fail_policy(FailPolicy::Fast {
		finish_within: Duration::ZERO,
	});
	let report = runner.run(root, stop).await;
	assert!(!report.success());
	assert!(
		report
			.work_report_list()
			.iter()
			.all(|work| work.outcome() == &WorkOutcome::Skipped)
	);
	assert_eq!(executor.trace(), []);
}

#[tokio::test]
async fn a_work_asking_an_unknown_pool_fails() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root").with_work_unit(unit("a").with_resource_request(request("missing", 1)));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-work-refused",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert_eq!(report.work_report_list()[0].outcome(), &WorkOutcome::Failed);
	assert!(!has_started(&executor.trace(), "a"));
	assert!(has_error(
		&sink,
		"work resource refused: unknown resource `missing`"
	));
}

#[tokio::test]
async fn a_work_asking_zero_of_a_resource_fails() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let pool = ResourcePool::new(ResourceId::new("slot"), 1);
	let root = job("root").with_work_unit(unit("a").with_resource_request(request("slot", 0)));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-work-zero",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_resource_pool(pool);
	let report = runner.run(root, stop).await;
	assert_eq!(report.work_report_list()[0].outcome(), &WorkOutcome::Failed);
	assert!(has_error(&sink, "resource request amount must be positive"));
}

#[tokio::test]
async fn a_work_waiting_on_a_resource_its_own_job_holds_stalls_and_is_skipped() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let pool = ResourcePool::new(ResourceId::new("slot"), 1);
	let root = job("root")
		.with_resource_request(request("slot", 1))
		.with_work_unit(unit("a").with_resource_request(request("slot", 1)));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-stalled",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_resource_pool(pool.clone());
	let report = runner.run(root, stop).await;
	assert!(!report.success());
	assert!(!report.cancelled());
	assert_eq!(
		report.work_report_list()[0].outcome(),
		&WorkOutcome::Skipped
	);
	assert!(!has_started(&executor.trace(), "a"));
	assert_eq!(pool.available(), 1);
}

#[tokio::test]
async fn a_refusing_budget_fails_the_work() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let budget = RefusingBudget;
	let root = job("root").with_work_unit(unit("a"));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-budget-refused",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_budget(&budget);
	let report = runner.run(root, stop).await;
	assert_eq!(report.work_report_list()[0].outcome(), &WorkOutcome::Failed);
	assert!(has_error(&sink, "work resource refused: budget closed"));
}

#[tokio::test]
async fn a_job_waiting_on_a_resource_its_failing_sibling_holds_is_skipped_under_fail_fast() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new().with_outcome(WorkId::new("fail"), WorkOutcome::Failed);
	let pool = ResourcePool::new(ResourceId::new("slot"), 1);
	let root = job("root")
		.with_child_job(
			job("first")
				.with_work_unit(unit("fail"))
				.with_resource_request(request("slot", 1)),
		)
		.with_child_job(
			job("second")
				.with_work_unit(unit("waiting"))
				.with_resource_request(request("slot", 1)),
		);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-job-contention",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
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
	assert_eq!(
		report.work_report_list()[1].outcome(),
		&WorkOutcome::Skipped
	);
	assert!(!has_started(&executor.trace(), "waiting"));
	assert_eq!(pool.available(), 1);
}

#[tokio::test]
async fn works_contending_a_resource_run_one_after_the_other() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let pool = ResourcePool::new(ResourceId::new("slot"), 1);
	let root = job("root")
		.with_work_unit(unit("a").with_resource_request(request("slot", 1)))
		.with_work_unit(unit("b").with_resource_request(request("slot", 1)));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-work-contention",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_resource_pool(pool.clone());
	let report = runner.run(root, stop).await;
	assert!(report.success());
	assert!(has_started(&executor.trace(), "b"));
	assert_eq!(pool.available(), 1);
}
