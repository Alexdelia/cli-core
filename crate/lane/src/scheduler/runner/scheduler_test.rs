use crate::JobId;
use crate::scheduler::job_state::{JobPhase, JobRuntime};
use crate::scheduler::test_support::{SchedulerRig, insert_job};

fn count_one_child(job: &mut JobRuntime) {
	job.completed_child_count = 1;
}

#[test]
fn updating_a_job_changes_only_a_known_one() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &[], JobPhase::RunningWork);
	scheduler.update_job(&JobId::new("absent"), count_one_child);
	scheduler.update_job(&JobId::new("job"), count_one_child);
	assert_eq!(scheduler.job_map.len(), 1);
	assert_eq!(
		scheduler.job_map[&JobId::new("job")].completed_child_count,
		1
	);
}
