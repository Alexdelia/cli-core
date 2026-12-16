use std::time::Duration;

use pipeline::{DurationHistory, Estimate, TaskId, estimate_from};

use crate::WorkUnit;

fn typical_duration(work_unit: &WorkUnit, history: &DurationHistory) -> Option<Duration> {
	history
		.typical(&TaskId::new(work_unit.id().as_str()))
		.or_else(|| work_unit.estimated_duration())
}

#[must_use]
pub fn estimate_work(work_unit: &WorkUnit, history: &DurationHistory) -> Estimate {
	estimate_from(typical_duration(work_unit, history), Duration::ZERO)
}

#[must_use]
pub fn work_weight(work_unit: &WorkUnit, history: &DurationHistory) -> u64 {
	typical_duration(work_unit, history).map_or_else(
		|| u64::from(work_unit.weight().max(1)),
		|duration| {
			u64::try_from(duration.as_millis())
				.unwrap_or(u64::MAX)
				.max(1)
		},
	)
}

#[must_use]
pub fn estimate_lane(work_unit_list: &[WorkUnit], history: &DurationHistory) -> Estimate {
	if work_unit_list.is_empty() {
		return Estimate::Unknown;
	}
	let mut total = Duration::ZERO;
	for work_unit in work_unit_list {
		let Some(typical) = typical_duration(work_unit, history) else {
			return Estimate::Unknown;
		};
		total = total.saturating_add(typical);
	}
	estimate_from(Some(total), Duration::ZERO)
}
