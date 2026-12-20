use crate::test_support::{
	FakeClock, FakeExecutor, FakeGate, RecordingSink, has_started, job, lane, request, runner, unit,
};
use crate::test_support::{count_payload, has_finished};
use crate::{
	Event, EventPayload, ReleasePoint, ReleaseStage, ResourceId, ResourcePool, RunId, WorkId,
};
use clock::Clock;
use futures::future::join;
use pipeline::StopSignal;
use std::sync::Arc;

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
