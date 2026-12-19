use std::time::Duration;

use pipeline::{DurationHistory, Estimate, TaskId};

use crate::{WorkId, WorkKind, WorkUnit, estimate_lane, work_weight};

fn unit(id: &str, weight: u32) -> WorkUnit {
	WorkUnit::new(WorkId::new(id), id, WorkKind::Test, weight)
}

#[test]
fn a_unit_without_any_duration_weighs_its_weight_and_at_least_one() {
	let history = DurationHistory::default();
	assert_eq!(work_weight(&unit("a", 4), &history), 4);
	assert_eq!(work_weight(&unit("b", 0), &history), 1);
}

#[test]
fn a_lane_estimate_is_unknown_when_empty_or_one_unit_has_no_duration() {
	let mut history = DurationHistory::default();
	history.record_success(&TaskId::new("known"), Duration::from_secs(3));
	assert_eq!(estimate_lane(&[], &history), Estimate::Unknown);
	assert_eq!(
		estimate_lane(&[unit("known", 1), unit("new", 1)], &history),
		Estimate::Unknown
	);
	assert_ne!(
		estimate_lane(&[unit("known", 1)], &history),
		Estimate::Unknown
	);
}
