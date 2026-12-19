use crate::scheduler::dispatch::work::handle_acquire;
use crate::scheduler::job_state::{JobPhase, WorkPhase};
use crate::scheduler::resource_state::{AcquireError, AcquireMessage, WorkHolding};
use crate::scheduler::test_support::{
	SchedulerRig, insert_job, set_work_phase, work_key, work_phase,
};
use crate::{EventPayload, JobId, WorkOutcome};

#[test]
fn resources_granted_to_a_finished_work_start_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a"], JobPhase::RunningWork);
	set_work_phase(&mut scheduler, &work_key("job", "a"), WorkPhase::Done);
	handle_acquire(
		&mut scheduler,
		AcquireMessage {
			key: work_key("job", "a"),
			result: Ok(WorkHolding {
				grant: None,
				guard_list: Vec::new(),
			}),
		},
	);
	assert!(scheduler.running_map.is_empty());
}

#[test]
fn a_cancelled_acquire_finishes_the_work_cancelled() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a", "b"], JobPhase::RunningWork);
	set_work_phase(&mut scheduler, &work_key("job", "a"), WorkPhase::Acquiring);
	handle_acquire(
		&mut scheduler,
		AcquireMessage {
			key: work_key("job", "a"),
			result: Err(AcquireError::Cancelled),
		},
	);
	let outcome = scheduler.job_map[&JobId::new("job")].work_runtime_list[0]
		.outcome
		.clone();
	assert_eq!(outcome, Some(WorkOutcome::Cancelled));
}

#[test]
fn an_unavailable_resource_for_an_unknown_work_emits_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	handle_acquire(
		&mut scheduler,
		AcquireMessage {
			key: work_key("absent", "a"),
			result: Err(AcquireError::Unavailable),
		},
	);
	assert_eq!(work_phase(&scheduler, &work_key("absent", "a")), None);
	drop(scheduler);
	assert_eq!(rig.payload_list(), Vec::<&EventPayload>::new());
}

#[test]
fn resources_granted_to_an_unknown_or_unsignalled_work_start_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a"], JobPhase::RunningWork);
	set_work_phase(&mut scheduler, &work_key("job", "a"), WorkPhase::Acquiring);
	for key in [work_key("absent", "a"), work_key("job", "a")] {
		handle_acquire(
			&mut scheduler,
			AcquireMessage {
				key,
				result: Ok(WorkHolding {
					grant: None,
					guard_list: Vec::new(),
				}),
			},
		);
	}
	assert!(scheduler.running_map.is_empty());
	assert_eq!(
		work_phase(&scheduler, &work_key("job", "a")),
		Some(WorkPhase::Acquiring)
	);
}
