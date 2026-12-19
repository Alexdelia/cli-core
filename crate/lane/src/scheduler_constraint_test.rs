use std::sync::Arc;
use std::time::Duration;

use clock::Clock;
use futures::future::join;
use pipeline::{FailPolicy, StopSignal};

use crate::test_support::{
	FakeClock, FakeExecutor, FakeGate, RecordingSink, has_started, job, lane, runner,
	started_position, unit,
};
use crate::{EventPayload, Readiness, RunReport, WorkConstraint, WorkId, WorkOutcome};

fn outcome_of<'report>(report: &'report RunReport, id: &str) -> &'report WorkOutcome {
	report
		.work_report_list()
		.iter()
		.find(|work| work.work_id().as_str() == id)
		.expect("work report")
		.outcome()
}

fn has_error(sink: &RecordingSink, fragment: &str) -> bool {
	sink.payload_list().into_iter().any(
		|payload| matches!(payload, EventPayload::Error { message } if message.contains(fragment)),
	)
}

#[tokio::test]
async fn a_before_constraint_runs_its_unit_first() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root").with_work_unit(unit("later")).with_work_unit(
		unit("sooner").with_constraint(WorkConstraint::Before(WorkId::new("later"))),
	);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-before",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert!(report.success());
	let trace = executor.trace();
	assert!(started_position(&trace, "sooner") < started_position(&trace, "later"));
}

#[tokio::test]
async fn a_failed_prerequisite_skips_its_dependant_under_keep_going() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new().with_outcome(WorkId::new("first"), WorkOutcome::Failed);
	let root = job("root").with_work_unit(unit("first")).with_work_unit(
		unit("second").with_constraint(WorkConstraint::After(WorkId::new("first"))),
	);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-blocked",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert_eq!(outcome_of(&report, "first"), &WorkOutcome::Failed);
	assert_eq!(outcome_of(&report, "second"), &WorkOutcome::Skipped);
	assert!(!has_started(&executor.trace(), "second"));
}

#[tokio::test]
async fn a_passed_prerequisite_lets_its_dependant_run() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root")
		.with_work_unit(unit("second").with_constraint(WorkConstraint::After(WorkId::new("first"))))
		.with_work_unit(unit("first"));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-prerequisite-passed",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert!(report.success());
	let trace = executor.trace();
	assert!(started_position(&trace, "first") < started_position(&trace, "second"));
}

#[tokio::test]
async fn units_of_one_group_never_run_together() {
	let clock = Arc::new(FakeClock::new());
	let first_gate = FakeGate::new();
	let second_gate = FakeGate::new();
	let executor = FakeExecutor::new()
		.with_gate(WorkId::new("first"), Arc::clone(&first_gate))
		.with_gate(WorkId::new("second"), Arc::clone(&second_gate));
	let root = job("root")
		.with_work_unit(unit("first").with_constraint(WorkConstraint::Group("db".into())))
		.with_work_unit(unit("second").with_constraint(WorkConstraint::Group("db".into())));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-group",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report_future = runner.run(root, stop);
	let trace_executor = executor.clone();
	let control = async move {
		first_gate.wait_entered().await;
		assert!(!has_started(&trace_executor.trace(), "second"));
		first_gate.release();
		second_gate.wait_entered().await;
		second_gate.release();
	};
	let (report, ()) = join(report_future, control).await;
	assert!(report.success());
}

#[tokio::test]
async fn a_unit_already_ready_runs_without_a_probe() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root").with_work_unit(unit("a").with_readiness(Readiness::ready("db")));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-ready",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert!(report.success());
	assert!(has_started(&executor.trace(), "a"));
}

#[tokio::test]
async fn a_unit_already_failed_fails_without_starting() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root =
		job("root").with_work_unit(unit("a").with_readiness(Readiness::failed("db", "down")));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-readiness-failed",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert_eq!(outcome_of(&report, "a"), &WorkOutcome::Failed);
	assert!(!has_started(&executor.trace(), "a"));
	assert!(has_error(&sink, "readiness failed: down"));
}

#[tokio::test]
async fn a_waiting_unit_without_a_probe_fails() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root").with_work_unit(unit("a").with_readiness(Readiness::waiting("db")));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-no-probe",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert_eq!(outcome_of(&report, "a"), &WorkOutcome::Failed);
	assert!(has_error(&sink, "no readiness probe configured"));
}

#[tokio::test]
async fn constraints_naming_an_unknown_work_are_ignored() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root")
		.with_work_unit(unit("after").with_constraint(WorkConstraint::After(WorkId::new("ghost"))))
		.with_work_unit(
			unit("before").with_constraint(WorkConstraint::Before(WorkId::new("ghost"))),
		);
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-ghost",
		vec![lane("lane-0", "lane-0")],
		&executor,
		clock_ref,
		&mut sink,
	);
	let report = runner.run(root, stop).await;
	assert!(report.success());
	assert!(has_started(&executor.trace(), "after"));
	assert!(has_started(&executor.trace(), "before"));
}

#[tokio::test]
async fn a_unit_failing_readiness_under_fail_fast_skips_every_pending_unit() {
	let clock = Arc::new(FakeClock::new());
	let executor = FakeExecutor::new();
	let root = job("root")
		.with_child_job(
			job("first")
				.with_work_unit(unit("broken").with_readiness(Readiness::failed("db", "down")))
				.with_work_unit(unit("next")),
		)
		.with_child_job(job("second").with_work_unit(unit("sibling")));
	let mut sink = RecordingSink::default();
	let clock_ref: &dyn Clock = clock.as_ref();
	let (_stop_switch, stop) = StopSignal::pair();
	let mut runner = runner(
		"run-readiness-fast",
		vec![lane("lane-0", "lane-0"), lane("lane-1", "lane-1")],
		&executor,
		clock_ref,
		&mut sink,
	)
	.with_fail_policy(FailPolicy::Fast {
		finish_within: Duration::ZERO,
	});
	let report = runner.run(root, stop).await;
	assert_eq!(outcome_of(&report, "broken"), &WorkOutcome::Failed);
	assert_eq!(outcome_of(&report, "next"), &WorkOutcome::Skipped);
	assert_eq!(outcome_of(&report, "sibling"), &WorkOutcome::Skipped);
	assert_eq!(executor.trace(), []);
}
