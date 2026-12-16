use std::time::Duration;

use crate::scheduler::completion::finish::finish_work;
use crate::scheduler::completion::outcome::{RunReport, WorkOutcome, WorkReport};
use crate::scheduler::job_state::{WorkKey, WorkPhase};
use crate::scheduler::runner::Scheduler;
use crate::{EventPayload, WorkId};

pub(crate) fn finalize(scheduler: &mut Scheduler<'_>) -> RunReport {
	let job_id_list: Vec<_> = scheduler.job_map.keys().cloned().collect();
	for job_id in job_id_list {
		finish_pending_works(scheduler, &job_id);
	}
	let elapsed = scheduler.elapsed();
	scheduler.progress.refresh(elapsed, Vec::new(), Vec::new());
	let snapshot = scheduler.progress.snapshot();
	scheduler
		.event_stream
		.emit(EventPayload::Summary { progress: snapshot });
	let mut work_report_list = Vec::new();
	for (job_id, job) in &scheduler.job_map {
		for work in &job.work_runtime_list {
			work_report_list.push(WorkReport::new(
				job_id.clone(),
				work.unit.id().clone(),
				work.outcome.clone().unwrap_or(WorkOutcome::Skipped),
				work.started_at,
				work.took,
			));
		}
	}
	RunReport::new(scheduler.stop_observed, elapsed, work_report_list)
}

fn finish_pending_works(scheduler: &mut Scheduler<'_>, job_id: &crate::JobId) {
	let work_id_list: Vec<WorkId> = scheduler.job_map.get(job_id).map_or_else(Vec::new, |job| {
		job.work_runtime_list
			.iter()
			.filter(|work| work.phase != WorkPhase::Done)
			.map(|work| work.unit.id().clone())
			.collect()
	});
	for work_id in work_id_list {
		let work_key = WorkKey::new(job_id.clone(), work_id);
		finish_work(scheduler, &work_key, WorkOutcome::Skipped, Duration::ZERO);
	}
}
