use crate::test_support::{
	FakeClock, FakeExecutor, FakeReadinessProbe, RecordingSink, has_started, job, lane, runner,
	unit,
};
use crate::test_support::{count_payload, has_finished};
use crate::{EventPayload, WorkOutcome};
use clock::Clock;
use futures::future::join;
use pipeline::StopSignal;
use std::sync::Arc;
use std::time::Duration;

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
