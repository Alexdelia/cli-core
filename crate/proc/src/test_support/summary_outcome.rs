use ui::{Event, Record, TaskOutcome};

pub(crate) fn summary_outcome(record_list: &[Record]) -> Option<TaskOutcome> {
	record_list.iter().find_map(|record| {
		if let Event::Summary {
			cached: _cached,
			duration_ms: _duration_ms,
			failed: _failed,
			outcome,
			passed: _passed,
			skipped: _skipped,
			total: _total,
			waiting: _waiting,
		} = record.event.clone()
		{
			Some(outcome)
		} else {
			None
		}
	})
}
