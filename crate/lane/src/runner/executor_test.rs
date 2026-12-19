use pipeline::StopSignal;

use crate::{
	JobId, Lane, LaneId, NoopSessionHook, RunId, SessionHook as _, WorkContext, WorkId, WorkKind,
	WorkUnit,
};

#[test]
fn a_work_context_names_its_run_job_unit_and_stop() {
	let unit = WorkUnit::new(WorkId::new("work"), "work", WorkKind::Test, 1);
	let (_switch, stop) = StopSignal::pair();
	let lane = Lane::new(LaneId::new("lane-0"), "lane-0");
	let context = WorkContext::new(
		RunId::new("run"),
		JobId::new("job"),
		unit.clone(),
		Some(lane.clone()),
		stop,
	);
	assert_eq!(context.run_id(), &RunId::new("run"));
	assert_eq!(context.job_id(), &JobId::new("job"));
	assert_eq!(context.work_unit(), &unit);
	assert_eq!(context.work_id(), &WorkId::new("work"));
	assert_eq!(context.lane(), Some(&lane));
	assert!(!context.stop().is_stopped());
}

#[test]
fn the_noop_hook_ignores_a_warning() {
	NoopSessionHook.warning("ignored");
}
