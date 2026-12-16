use std::time::Duration;

use crate::{
	Event, EventPayload, EventSink, JobId, LaneId, Progress, Readiness, ReadinessState, ResourceId,
	ResourceRequest, RunId,
};

#[derive(Debug, Default)]
struct RecordingSink {
	event_list: Vec<Event>,
}

impl EventSink for RecordingSink {
	fn emit(&mut self, event: Event) {
		self.event_list.push(event);
	}
}

#[test]
fn event_and_progress_payloads_round_trip_through_json() {
	let mut progress = Progress::new(3);
	progress.set_rate_unit("tests/s");
	progress.record_finished(true, Duration::from_secs(2));
	let event = Event::new(
		RunId::new("run-1"),
		7,
		Duration::from_secs(3),
		EventPayload::Progress {
			progress: progress.clone(),
		},
	);

	let json = serde_json::to_string(&event).expect("serialize event");
	let decoded: Event = serde_json::from_str(&json).expect("deserialize event");
	assert_eq!(decoded, event);
	assert_eq!(decoded.run_id(), &RunId::new("run-1"));
	assert_eq!(decoded.sequence(), 7);
	assert_eq!(decoded.at(), Duration::from_secs(3));
	assert_eq!(decoded.payload(), &EventPayload::Progress { progress });
}

#[test]
fn event_round_trips_resource_and_readiness_payloads() {
	let request = ResourceRequest::new(ResourceId::new("database"), 1);
	let acquired = Event::new(
		RunId::new("run-2"),
		1,
		Duration::from_millis(100),
		EventPayload::ResourceAcquired {
			job_id: JobId::new("job-1"),
			request,
		},
	);
	let acquired_json = serde_json::to_string(&acquired).expect("serialize acquired event");
	let acquired_decoded: Event =
		serde_json::from_str(&acquired_json).expect("deserialize acquired event");
	assert_eq!(acquired_decoded, acquired);

	let readiness = Readiness::waiting("database ready");
	assert_eq!(readiness.state(), &ReadinessState::Waiting);
	let event = Event::new(
		RunId::new("run-2"),
		2,
		Duration::from_millis(200),
		EventPayload::Started {
			job_id: JobId::new("job-1"),
			lane_id: LaneId::new("lane-1"),
		},
	);
	let started_json = serde_json::to_string(&event).expect("serialize started event");
	let started_decoded: Event =
		serde_json::from_str(&started_json).expect("deserialize started event");
	assert_eq!(started_decoded, event);

	let mut sink = RecordingSink::default();
	sink.emit(acquired);
	sink.emit(started_decoded);
	assert_eq!(sink.event_list.len(), 2);
}
