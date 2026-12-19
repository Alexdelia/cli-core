use crate::{JobId, LaneId, ResourceId, RunId, WorkId};

#[test]
fn identifiers_display_and_are_unique_by_value() {
	let run_id = RunId::new("run-a");
	assert_eq!(run_id.to_string(), "run-a");
	assert_eq!(run_id.as_str(), "run-a");
	assert_ne!(run_id, RunId::new("run-b"));

	let lane_id = LaneId::new("lane-1");
	assert_eq!(lane_id.to_string(), "lane-1");
	assert_eq!(lane_id.as_str(), "lane-1");
	assert_ne!(lane_id, LaneId::new("lane-2"));

	let job_id = JobId::new("job-1");
	assert_eq!(job_id.to_string(), "job-1");
	assert_eq!(job_id.as_str(), "job-1");
	assert_ne!(job_id, JobId::new("job-2"));

	let work_id = WorkId::new("work-1");
	assert_eq!(work_id.to_string(), "work-1");
	assert_ne!(work_id, WorkId::new("work-2"));
}

#[test]
fn a_resource_id_displays_its_value() {
	let resource_id = ResourceId::new("database");
	assert_eq!(resource_id.to_string(), "database");
	assert_eq!(resource_id.as_str(), "database");
}
