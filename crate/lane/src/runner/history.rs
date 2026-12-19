use std::time::Duration;

use pipeline::{DurationHistory, Estimate, TaskId};

use crate::WorkUnit;

#[must_use]
pub(crate) fn estimate(work_unit: &WorkUnit, history: &DurationHistory) -> Estimate {
	crate::estimate_work(work_unit, history)
}

pub(crate) fn record_success(history: &mut DurationHistory, work_unit: &WorkUnit, took: Duration) {
	history.record_success(&TaskId::new(work_unit.id().as_str()), took);
}
