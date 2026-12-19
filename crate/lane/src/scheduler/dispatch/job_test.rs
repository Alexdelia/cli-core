use crate::scheduler::dispatch::job::enter_running_work;
use crate::scheduler::dispatch::start_job;
use crate::scheduler::test_support::SchedulerRig;
use crate::{EventPayload, JobId};

#[test]
fn starting_an_unknown_job_emits_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	start_job(&mut scheduler, &JobId::new("absent"));
	assert!(!enter_running_work(&mut scheduler, &JobId::new("absent")));
	drop(scheduler);
	assert_eq!(rig.payload_list(), Vec::<&EventPayload>::new());
}
