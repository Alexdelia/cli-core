use crate::WorkUnit;
use crate::scheduler::job_state::{JobPhase, WorkKey, WorkPhase, WorkRuntime};
use crate::scheduler::runner::Scheduler;

pub(super) fn work_runtime_mut<'scheduler>(
	scheduler: &'scheduler mut Scheduler<'_>,
	key: &WorkKey,
) -> Option<&'scheduler mut WorkRuntime> {
	scheduler
		.job_map
		.get_mut(&key.job_id)?
		.work_runtime_list
		.iter_mut()
		.find(|work| work.unit.id() == &key.work_id)
}

pub(super) fn update_work(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	update: impl FnOnce(&mut WorkRuntime),
) {
	if let Some(work) = work_runtime_mut(scheduler, key) {
		update(work);
	}
}

pub(super) fn work_snapshot(scheduler: &Scheduler<'_>, key: &WorkKey) -> Option<(WorkUnit, bool)> {
	let job = scheduler.job_map.get(&key.job_id)?;
	if job.phase != JobPhase::RunningWork {
		return None;
	}
	let work = job
		.work_runtime_list
		.iter()
		.find(|work| work.unit.id() == &key.work_id)?;
	if work.phase != WorkPhase::Queued {
		return None;
	}
	Some((work.unit.clone(), job.spec.lane_required()))
}
