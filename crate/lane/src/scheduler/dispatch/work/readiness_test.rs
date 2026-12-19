use crate::scheduler::dispatch::work::{handle_readiness, readiness_continue};
use crate::scheduler::job_state::{JobPhase, WorkPhase};
use crate::scheduler::readiness_state::{ReadinessError, ReadinessMessage};
use crate::scheduler::test_support::{
	SchedulerRig, insert_job, set_work_phase, work_key, work_phase,
};
use crate::test_support::unit;
use crate::{EventPayload, Readiness};

#[test]
fn readiness_for_an_unknown_work_emits_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	let key = work_key("absent", "a");
	assert!(readiness_continue(
		&mut scheduler,
		&key,
		&unit("a").with_readiness(Readiness::ready("db"))
	));
	assert!(!readiness_continue(
		&mut scheduler,
		&key,
		&unit("a").with_readiness(Readiness::waiting("db"))
	));
	handle_readiness(
		&mut scheduler,
		ReadinessMessage {
			key,
			result: Ok(Readiness::ready("db")),
		},
	);
	assert!(scheduler.readiness_map.is_empty());
	drop(scheduler);
	assert_eq!(rig.payload_list(), Vec::<&EventPayload>::new());
}

#[test]
fn a_cancelled_readiness_wait_finishes_the_work() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a", "b"], JobPhase::RunningWork);
	set_work_phase(
		&mut scheduler,
		&work_key("job", "a"),
		WorkPhase::WaitingReadiness,
	);
	handle_readiness(
		&mut scheduler,
		ReadinessMessage {
			key: work_key("job", "a"),
			result: Err(ReadinessError::Cancelled),
		},
	);
	assert_eq!(
		work_phase(&scheduler, &work_key("job", "a")),
		Some(WorkPhase::Done)
	);
}
