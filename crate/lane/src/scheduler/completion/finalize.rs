use crate::EventPayload;
use crate::scheduler::completion::outcome::{RunReport, WorkOutcome, WorkReport};
use crate::scheduler::runner::Scheduler;

pub(crate) fn finalize(scheduler: &mut Scheduler<'_>) -> RunReport {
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
