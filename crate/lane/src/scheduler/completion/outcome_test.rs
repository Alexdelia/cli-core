use std::time::Duration;

use crate::{JobId, WorkId, WorkOutcome, WorkReport};

#[test]
fn a_work_report_names_its_job_work_start_and_duration() {
	let report = WorkReport::new(
		JobId::new("job"),
		WorkId::new("work"),
		WorkOutcome::Passed,
		Some(Duration::from_secs(1)),
		Duration::from_secs(2),
	);
	assert_eq!(report.job_id(), &JobId::new("job"));
	assert_eq!(report.work_id(), &WorkId::new("work"));
	assert_eq!(report.started_at(), Some(Duration::from_secs(1)));
	assert_eq!(report.took(), Duration::from_secs(2));
}
