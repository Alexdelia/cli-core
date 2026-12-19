use std::time::Duration;

use pipeline::{FailPolicy, StopSwitch, keeps_running};

use crate::EventPayload;
use crate::runner::estimate;
use crate::scheduler::completion::{WorkOutcome, finish_work, maybe_complete_job};
use crate::scheduler::job_state::{JobHealth, JobPhase, WorkKey, WorkPhase};
use crate::scheduler::runner::Scheduler;

pub(crate) fn handle_stalled(scheduler: &mut Scheduler<'_>) {
	scheduler.failed = true;
	scheduler.failed_fast = true;
	cancel_pending(scheduler, None);
	let job_id_list: Vec<_> = scheduler.job_map.keys().cloned().collect();
	for job_id in job_id_list {
		maybe_complete_job(scheduler, &job_id);
	}
}

pub(crate) fn handle_stop(scheduler: &mut Scheduler<'_>) {
	scheduler.stop_observed = true;
	cancel_pending(scheduler, None);
}

pub(crate) fn job_resource_refused(
	scheduler: &mut Scheduler<'_>,
	job_id: &crate::JobId,
	message: &str,
) {
	scheduler.event_stream.emit(EventPayload::Error {
		message: format!("job {job_id} resource refusal: {message}"),
	});
	scheduler.update_job(job_id, |job| {
		job.health = JobHealth::Failed;
		job.phase = JobPhase::RunningWork;
	});
	scheduler.failed = true;
	if let FailPolicy::Fast { finish_within } = scheduler.fail_policy
		&& !scheduler.failed_fast
	{
		scheduler.failed_fast = true;
		cancel_pending(scheduler, Some(finish_within));
	}
	let work_key_list: Vec<WorkKey> = scheduler.job_map.get(job_id).map_or_default(|job| {
		job.work_runtime_list
			.iter()
			.filter(|work| work.phase != WorkPhase::Done)
			.map(|work| WorkKey::new(job_id.clone(), work.unit.id().clone()))
			.collect()
	});
	for key in work_key_list {
		finish_work(scheduler, &key, WorkOutcome::Skipped, Duration::ZERO);
	}
	maybe_complete_job(scheduler, job_id);
}

fn cancel_pending(scheduler: &mut Scheduler<'_>, finish_within: Option<Duration>) {
	let history = &*scheduler.history;
	let mut skip_key_list = Vec::new();
	for (job_id, job) in &mut scheduler.job_map {
		if job.phase == JobPhase::WaitingResources {
			job.phase = JobPhase::RunningWork;
		}
		if job.phase != JobPhase::RunningWork {
			continue;
		}
		for work in &mut job.work_runtime_list {
			match work.phase {
				WorkPhase::Acquiring
				| WorkPhase::Queued
				| WorkPhase::WaitingReadiness
				| WorkPhase::WaitingResource => {
					skip_key_list.push(WorkKey::new(job_id.clone(), work.unit.id().clone()));
				}
				WorkPhase::Running => {
					let keep = finish_within.is_some_and(|window| {
						keeps_running(estimate(&work.unit, history), window, false)
					});
					if !keep {
						work.stop_switch.take().iter().for_each(StopSwitch::stop);
					}
				}
				WorkPhase::Done => {}
			}
		}
	}
	for key in skip_key_list {
		finish_work(scheduler, &key, WorkOutcome::Skipped, Duration::ZERO);
	}
}

pub(crate) fn record_work_failure(scheduler: &mut Scheduler<'_>, _key: &WorkKey) {
	scheduler.failed = true;
	if let FailPolicy::Fast { finish_within } = scheduler.fail_policy
		&& !scheduler.failed_fast
	{
		scheduler.failed_fast = true;
		cancel_pending(scheduler, Some(finish_within));
	}
}
