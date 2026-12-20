use crate::test_support::FakeTrace;
use crate::{Event, EventPayload};

pub(crate) fn has_finished(trace: &[FakeTrace], id: &str) -> bool {
	trace
		.iter()
		.any(|entry| matches!(entry, FakeTrace::Finished(work_id, _) if work_id.as_str() == id))
}

pub(crate) fn count_payload(
	event_list: &[Event],
	predicate: impl Fn(&EventPayload) -> bool,
) -> usize {
	event_list
		.iter()
		.filter(|event| predicate(event.payload()))
		.count()
}
