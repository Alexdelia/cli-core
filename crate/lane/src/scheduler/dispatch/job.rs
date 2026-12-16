use crate::scheduler::completion::{mark_job_started_event, maybe_complete_job};
use crate::scheduler::dispatch::release::apply_release_stage;
use crate::scheduler::job_state::{EventFlag, JobPhase};
use crate::scheduler::runner::{Scheduler, refresh_progress};
use crate::{EventPayload, JobId, ReleaseStage};

pub(crate) fn start_job(scheduler: &mut Scheduler<'_>, job_id: &JobId) {
	let elapsed = scheduler.elapsed();
	let Some(job) = scheduler.job_map.get_mut(job_id) else {
		return;
	};
	job.queued_started_at = Some(elapsed);
	job.started_at = Some(elapsed);
	let work_id_list: Vec<crate::WorkId> = job
		.work_runtime_list
		.iter()
		.map(|work| work.unit.id().clone())
		.collect();
	let requests_resources = !job.spec.resource_request_list().is_empty();
	scheduler.event_stream.emit(EventPayload::Queued {
		job_id: job_id.clone(),
	});
	for work_id in work_id_list {
		scheduler.event_stream.emit(EventPayload::WorkQueued {
			job_id: job_id.clone(),
			work_id,
		});
	}
	scheduler.hook.job_started(job_id);
	if requests_resources {
		if let Some(waiting_job) = scheduler.job_map.get_mut(job_id) {
			waiting_job.phase = JobPhase::WaitingResources;
		}
	} else {
		let _changed = enter_running_work(scheduler, job_id);
	}
}

pub(crate) fn enter_running_work(scheduler: &mut Scheduler<'_>, job_id: &JobId) -> bool {
	let Some(job) = scheduler.job_map.get_mut(job_id) else {
		return false;
	};
	job.phase = JobPhase::RunningWork;
	job.before_work_flag = EventFlag::Emitted;
	apply_release_stage(scheduler, job_id, ReleaseStage::BeforeWorkUnit);
	mark_job_started_event(scheduler, job_id);
	refresh_progress(scheduler);
	maybe_complete_job(scheduler, job_id);
	true
}
