use crate::JobId;
use crate::WorkId;
use crate::scheduler::dispatch::work::dispatch_work;
use crate::scheduler::job_state::{JobPhase, WorkPhase};
use crate::scheduler::test_support::{SchedulerRig, insert_job, set_work_phase, work_key};

#[test]
fn only_a_queued_work_of_a_running_job_dispatches() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	let job_id = JobId::new("job");
	assert!(!dispatch_work(&mut scheduler, &job_id, &WorkId::new("a")));
	insert_job(&mut scheduler, "job", &["a"], JobPhase::WaitingResources);
	assert!(!dispatch_work(&mut scheduler, &job_id, &WorkId::new("a")));
	scheduler.update_job(&job_id, |job| job.phase = JobPhase::RunningWork);
	assert!(!dispatch_work(
		&mut scheduler,
		&job_id,
		&WorkId::new("ghost")
	));
	set_work_phase(&mut scheduler, &work_key("job", "a"), WorkPhase::Running);
	assert!(!dispatch_work(&mut scheduler, &job_id, &WorkId::new("a")));
}
