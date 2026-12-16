use std::time::Duration;

use pipeline::{FailPolicy, keeps_running};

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
		let all_done = scheduler.job_map.get(&job_id).is_some_and(|job| {
			job.work_runtime_list
				.iter()
				.all(|work| work.phase == WorkPhase::Done)
		});
		if all_done {
			maybe_complete_job(scheduler, &job_id);
		}
	}
}

pub(crate) fn handle_stop(scheduler: &mut Scheduler<'_>) {
	if scheduler.stop_observed {
		return;
	}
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
	if let Some(job) = scheduler.job_map.get_mut(job_id) {
		job.health = JobHealth::Failed;
		if job.phase == JobPhase::WaitingResources {
			job.phase = JobPhase::RunningWork;
		}
	}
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
	let job_id_list: Vec<_> = scheduler.job_map.keys().cloned().collect();
	let mut skip_key_list = Vec::new();
	let mut stop_key_list = Vec::new();
	for job_id in job_id_list {
		if let Some(job) = scheduler.job_map.get_mut(&job_id)
			&& job.phase == JobPhase::WaitingResources
		{
			job.phase = JobPhase::RunningWork;
		}
		let Some(job) = scheduler.job_map.get(&job_id) else {
			continue;
		};
		if job.phase != JobPhase::RunningWork {
			continue;
		}
		for work in &job.work_runtime_list {
			let key = WorkKey::new(job_id.clone(), work.unit.id().clone());
			match work.phase {
				WorkPhase::Acquiring
				| WorkPhase::Queued
				| WorkPhase::WaitingReadiness
				| WorkPhase::WaitingResource => {
					skip_key_list.push(key);
				}
				WorkPhase::Running => {
					let keep = finish_within.is_some_and(|window| {
						keeps_running(estimate(&work.unit, scheduler.history), window, false)
					});
					if !keep {
						stop_key_list.push(key);
					}
				}
				WorkPhase::Done => {}
			}
		}
	}
	for key in stop_key_list {
		if let Some(work) = scheduler.job_map.get_mut(&key.job_id).and_then(|job| {
			job.work_runtime_list
				.iter_mut()
				.find(|work| work.unit.id() == &key.work_id)
		}) && let Some(switch) = work.stop_switch.take()
		{
			switch.stop();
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
