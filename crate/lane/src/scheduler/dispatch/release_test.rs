use crate::scheduler::dispatch::apply_release_stage;
use crate::scheduler::job_state::{JobPhase, JobRuntime};
use crate::scheduler::test_support::SchedulerRig;
use crate::test_support::job;
use crate::{EventPayload, JobId, ReleasePoint, ReleaseStage, ResourceId};

#[test]
fn releasing_for_an_unknown_job_or_an_unheld_resource_emits_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	apply_release_stage(
		&mut scheduler,
		&JobId::new("absent"),
		ReleaseStage::AfterWorkUnit,
	);
	let spec = job("job").with_release_point(ReleasePoint::resource(
		ReleaseStage::AfterWorkUnit,
		ResourceId::new("slot"),
	));
	let mut runtime = JobRuntime::new(spec, None);
	runtime.phase = JobPhase::RunningWork;
	drop(scheduler.job_map.insert(JobId::new("job"), runtime));
	apply_release_stage(
		&mut scheduler,
		&JobId::new("job"),
		ReleaseStage::AfterWorkUnit,
	);
	drop(scheduler);
	assert_eq!(rig.payload_list(), Vec::<&EventPayload>::new());
}
