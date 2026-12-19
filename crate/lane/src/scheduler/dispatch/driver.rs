use crate::EventPayload;
use crate::scheduler::dispatch::job::enter_running_work;
use crate::scheduler::dispatch::work::dispatch_work;
use crate::scheduler::failure::job_resource_refused;
use crate::scheduler::job_state::{JobPhase, WorkPhase};
use crate::scheduler::resource_state::AcquireError;
use crate::scheduler::runner::Scheduler;

pub(crate) fn dispatch(scheduler: &mut Scheduler<'_>) {
	if is_terminal(scheduler) {
		return;
	}
	loop {
		let mut changed = false;
		let job_id_list: Vec<_> = scheduler.job_map.keys().cloned().collect();
		for job_id in &job_id_list {
			if is_terminal(scheduler) {
				return;
			}
			changed |= dispatch_job_resource(scheduler, job_id);
		}
		for job_id in &job_id_list {
			if is_terminal(scheduler) {
				return;
			}
			changed |= dispatch_job_work(scheduler, job_id);
		}
		if !changed {
			return;
		}
	}
}

fn dispatch_job_resource(scheduler: &mut Scheduler<'_>, job_id: &crate::JobId) -> bool {
	let Some(job_request_list) = scheduler
		.job_map
		.get(job_id)
		.filter(|job| job.phase == JobPhase::WaitingResources)
		.map(|job| job.spec.resource_request_list().to_vec())
	else {
		return false;
	};
	match scheduler.resource_state.request_job(&job_request_list) {
		Ok(held_list) => {
			let acquired_request_list: Vec<_> =
				held_list.iter().map(|held| held.request.clone()).collect();
			scheduler.update_job(job_id, |resource_job| {
				resource_job.held_resource_list = held_list;
			});
			for acquired_request in acquired_request_list {
				scheduler.event_stream.emit(EventPayload::ResourceAcquired {
					job_id: job_id.clone(),
					request: acquired_request,
				});
			}
			enter_running_work(scheduler, job_id)
		}
		Err(AcquireError::Cancelled | AcquireError::Unavailable) => false,
		Err(AcquireError::Refused(message)) => {
			job_resource_refused(scheduler, job_id, &message);
			true
		}
	}
}

fn dispatch_job_work(scheduler: &mut Scheduler<'_>, job_id: &crate::JobId) -> bool {
	let Some(work_id_list) = scheduler
		.job_map
		.get(job_id)
		.filter(|job| job.phase == JobPhase::RunningWork)
		.map(|job| {
			job.work_runtime_list
				.iter()
				.filter(|work| work.phase == WorkPhase::Queued)
				.map(|work| work.unit.id().clone())
				.collect::<Vec<_>>()
		})
	else {
		return false;
	};
	let mut changed = false;
	for work_id in work_id_list {
		if is_terminal(scheduler) {
			break;
		}
		changed |= dispatch_work(scheduler, job_id, &work_id);
	}
	changed
}

const fn is_terminal(scheduler: &Scheduler<'_>) -> bool {
	scheduler.failed_fast || scheduler.stop_observed
}
