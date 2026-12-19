use std::sync::Arc;
use std::time::Duration;

use clock::Clock;
use futures::future::join;
use pipeline::{DurationHistory, FailPolicy, StopSignal, TaskId};
use tokio::task::yield_now;

use crate::test_support::{
	FakeClock, FakeExecutor, FakeGate, RecordingSink, has_started, job, lane, runner, unit,
};
use crate::{RunReport, WorkConstraint, WorkId, WorkOutcome};

fn outcome_of<'report>(report: &'report RunReport, id: &str) -> &'report WorkOutcome {
	report
		.work_report_list()
		.iter()
		.find(|work| work.work_id().as_str() == id)
		.expect("work report")
		.outcome()
}

fn fail_fast_within(finish_within: Duration) -> FailPolicy {
	FailPolicy::Fast { finish_within }
}

#[tokio::test]
async fn fail_fast_stops_running_work_without_an_estimate() {
	let clock = Arc::new(FakeClock::new());
	let fail_gate = FakeGate::new();
	let long_gate = FakeGate::new();
	let executor = FakeExecutor::new()
		.with_gate(WorkId::new("fail"), Arc::clone(&fail_gate))
		.with_outcome(WorkId::new("fail"), WorkOutcome::Failed)
		.with_gate(WorkId::new("long"), Arc::clone(&long_gate));
	let root = job("root")
		.with_work_unit(unit("fail"))
		.with_work_unit(unit("long"));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-fast-stop",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_fail_policy(fail_fast_within(Duration::ZERO));
	let report_future = runner.run(root, stop);
	let control = async move {
		join(fail_gate.wait_entered(), long_gate.wait_entered()).await;
		fail_gate.release();
	};
	let (report, ()) = join(report_future, control).await;
	assert_eq!(outcome_of(&report, "fail"), &WorkOutcome::Failed);
	assert_eq!(outcome_of(&report, "long"), &WorkOutcome::Cancelled);
}

#[tokio::test]
async fn fail_fast_lets_running_work_estimated_within_the_window_finish() {
	let clock = Arc::new(FakeClock::new());
	let fail_gate = FakeGate::new();
	let long_gate = FakeGate::new();
	let executor = FakeExecutor::new()
		.with_gate(WorkId::new("fail"), Arc::clone(&fail_gate))
		.with_outcome(WorkId::new("fail"), WorkOutcome::Failed)
		.with_gate(WorkId::new("long"), Arc::clone(&long_gate));
	let mut history = DurationHistory::default();
	history.record_success(&TaskId::new("long"), Duration::from_secs(1));
	let root = job("root")
		.with_work_unit(unit("fail"))
		.with_work_unit(unit("long"));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-fast-keep",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_history(history)
	.with_fail_policy(fail_fast_within(Duration::from_secs(60)));
	let report_future = runner.run(root, stop);
	let control = async move {
		join(fail_gate.wait_entered(), long_gate.wait_entered()).await;
		fail_gate.release();
		yield_now().await;
		long_gate.release();
	};
	let (report, ()) = join(report_future, control).await;
	assert_eq!(outcome_of(&report, "fail"), &WorkOutcome::Failed);
	assert_eq!(outcome_of(&report, "long"), &WorkOutcome::Passed);
}

#[tokio::test]
async fn fail_fast_skips_every_child_job_not_yet_launched() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new().with_outcome(WorkId::new("fail"), WorkOutcome::Failed);
	let root = job("root").with_work_unit(unit("fail")).with_child_job(
		job("child")
			.with_work_unit(unit("child-work"))
			.with_child_job(job("grandchild").with_work_unit(unit("grandchild-work"))),
	);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-fast-children",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_fail_policy(fail_fast_within(Duration::ZERO));
	let report = runner.run(root, stop).await;
	assert!(!report.success());
	assert_eq!(outcome_of(&report, "child-work"), &WorkOutcome::Skipped);
	assert_eq!(
		outcome_of(&report, "grandchild-work"),
		&WorkOutcome::Skipped
	);
	assert!(!has_started(&executor.trace(), "child-work"));
	assert!(!has_started(&executor.trace(), "grandchild-work"));
}

#[tokio::test]
async fn a_failing_child_fails_its_parent_under_fail_fast() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new().with_outcome(WorkId::new("fail"), WorkOutcome::Failed);
	let root = job("root")
		.with_child_job(job("first").with_work_unit(unit("fail")))
		.with_child_job(job("second").with_work_unit(unit("other")));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-fast-child",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_fail_policy(fail_fast_within(Duration::ZERO));
	let report = runner.run(root, stop).await;
	assert!(!report.success());
	assert_eq!(outcome_of(&report, "fail"), &WorkOutcome::Failed);
}

#[tokio::test]
async fn a_run_stopped_before_it_starts_skips_every_work() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root").with_work_unit(unit("a"));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (stop_switch, stop) = StopSignal::pair();
	stop_switch.stop();
	let mut runner = runner(
		"run-stopped-early",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert!(report.cancelled());
	assert_eq!(outcome_of(&report, "a"), &WorkOutcome::Skipped);
	assert_eq!(executor.trace(), []);
}

#[tokio::test]
async fn a_stop_arriving_with_a_finished_work_skips_its_dependant() {
	let clock = Arc::new(FakeClock::new());
	let first_gate = FakeGate::new();
	let executor = FakeExecutor::new().with_gate(WorkId::new("first"), Arc::clone(&first_gate));
	let root = job("root").with_work_unit(unit("first")).with_work_unit(
		unit("second").with_constraint(WorkConstraint::After(WorkId::new("first"))),
	);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-stop-with-finish",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report_future = runner.run(root, stop);
	let control = async move {
		first_gate.wait_entered().await;
		first_gate.release();
		stop_switch.stop();
	};
	let (report, ()) = join(report_future, control).await;
	assert!(report.cancelled());
	assert_eq!(outcome_of(&report, "first"), &WorkOutcome::Passed);
	assert_eq!(outcome_of(&report, "second"), &WorkOutcome::Skipped);
	assert!(!has_started(&executor.trace(), "second"));
}
