use std::time::Duration;

use crate::runner::EventStream;
use crate::test_support::{FakeClock, RecordingSink};
use crate::{EventPayload, RunId};

#[test]
fn an_event_stream_debug_names_its_run_and_sequence() {
	let clock = FakeClock::new();
	let mut sink = RecordingSink::default();
	let mut stream = EventStream::new(RunId::new("run"), &clock, Duration::ZERO, &mut sink);
	stream.emit(EventPayload::Error {
		message: "first".to_owned(),
	});
	assert_eq!(
		format!("{stream:?}"),
		"EventStream { run_id: RunId(\"run\"), sequence: 1, .. }"
	);
}
