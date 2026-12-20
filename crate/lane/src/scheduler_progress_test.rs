use crate::test_support::{
	FakeClock, FakeExecutor, FakeGate, RecordingSink, job, lane, runner, unit,
};
use crate::{Event, EventPayload, Progress, WorkId};
use clock::Clock;
use futures::future::join;
use pipeline::{StopSignal, TaskId};
use std::sync::Arc;
use std::time::Duration;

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
