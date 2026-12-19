use std::mem::take;
use std::time::Duration;

use crate::scheduler::completion::finish_work;
use crate::scheduler::completion::outcome::WorkOutcome;
use crate::scheduler::dispatch::release_every_lane;
use crate::scheduler::dispatch::wake_waiting_resource;
use crate::scheduler::job_state::{
	EventFlag, HeldResource, JobHealth, JobPhase, JobRuntime, WorkKey,
};
use crate::scheduler::runner::Scheduler;
use crate::{EventPayload, JobId, JobSpec};

pub(crate) fn release_every_resource(scheduler: &mut Scheduler<'_>, job_id: &JobId) {
	let resource_list = {
		let Some(job) = scheduler.job_map.get_mut(job_id) else {
			return;
		};
		take(&mut job.held_resource_list)
	};
	for held in resource_list {
		let HeldResource { guard, request } = held;
		drop(guard);
		scheduler.event_stream.emit(EventPayload::ResourceReleased {
			job_id: job_id.clone(),
			request,
		});
		wake_waiting_resource(scheduler);
	}
	release_every_lane(scheduler, job_id);
}

pub(crate) fn finish_job_event(
	scheduler: &mut Scheduler<'_>,
	job_id: &JobId,
	success: bool,
	took: Duration,
) {
	if let Some(job) = scheduler.job_map.get_mut(job_id) {
		if job.finish_flag == EventFlag::Emitted {
			return;
		}
		job.finish_flag = EventFlag::Emitted;
	}
	scheduler.event_stream.emit(EventPayload::Finished {
		job_id: job_id.clone(),
		success,
		took,
	});
	scheduler.hook.job_finished(job_id, success, took);
}

pub(crate) fn skip_job_tree(
	scheduler: &mut Scheduler<'_>,
	spec: &JobSpec,
	parent_id: Option<JobId>,
) {
	let job_id = spec.id().clone();
	let child_job_list = spec.child_job_list().to_vec();
	let work_id_list: Vec<crate::WorkId> = spec
		.work_unit_list()
		.iter()
		.map(|unit| unit.id().clone())
		.collect();
	let mut runtime = JobRuntime::new(spec.clone(), parent_id);
	runtime.phase = JobPhase::Completed;
	runtime.health = JobHealth::Failed;
	runtime.started_at = Some(scheduler.elapsed());
	runtime.finish_flag = EventFlag::Pending;
	drop(scheduler.job_map.insert(job_id.clone(), runtime));
	for work_id in work_id_list {
		let work_key = WorkKey::new(job_id.clone(), work_id);
		finish_work(scheduler, &work_key, WorkOutcome::Skipped, Duration::ZERO);
	}
	finish_job_event(scheduler, &job_id, false, Duration::ZERO);
	for child_spec in &child_job_list {
		skip_job_tree(scheduler, child_spec, Some(job_id.clone()));
	}
}
