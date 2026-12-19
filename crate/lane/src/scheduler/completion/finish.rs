use std::time::Duration;

use pipeline::{StopSignal, StopSwitch};

use crate::runner::record_success;
use crate::scheduler::completion::job::maybe_complete_job;
use crate::scheduler::dispatch::{
	apply_release_stage, release_every_idle_lane, wake_waiting_resource,
};
use crate::scheduler::failure::record_work_failure;
use crate::scheduler::job_state::{HeldResource, JobHealth, LaneReservation, WorkKey, WorkPhase};
use crate::scheduler::resource_state::WorkHolding;
use crate::scheduler::runner::{Scheduler, refresh_progress};
use crate::{EventPayload, ReleaseStage, WorkOutcome, WorkUnit};

#[derive(Debug)]
struct FinishedWork {
	lanes: Option<LaneReservation>,
	resources: Option<WorkHolding>,
	stop_signal: Option<StopSignal>,
	stop_switch: Option<StopSwitch>,
	unit: WorkUnit,
}

pub(crate) fn finish_work(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	outcome: WorkOutcome,
	took: Duration,
) {
	let failed = outcome.failed();
	let succeeded = outcome.success();
	let crash_message = crashed_message(&outcome);
	let Some(finished_work) = mark_work_done(scheduler, key, &outcome, took) else {
		return;
	};
	remove_pending_future(scheduler, key);
	stop_work(finished_work.stop_switch, finished_work.stop_signal);
	clear_active_lane(scheduler, key, finished_work.lanes);
	if let Some(resources) = finished_work.resources {
		release_work_resource(scheduler, &key.job_id, resources);
	}
	if succeeded {
		record_success(scheduler.history, &finished_work.unit, took);
	}
	record_completed_work(scheduler, key, failed, succeeded);
	apply_release_stage(scheduler, &key.job_id, ReleaseStage::AfterWorkUnit);
	emit_work_finished(scheduler, key, outcome, took);
	if let Some(message) = crash_message {
		scheduler.event_stream.emit(EventPayload::Error {
			message: format!(
				"work {name} crashed: {message}",
				name = finished_work.unit.name()
			),
		});
	}
	refresh_progress(scheduler);
	if failed {
		record_work_failure(scheduler, key);
	}
	maybe_complete_job(scheduler, &key.job_id);
}

fn clear_active_lane(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	lane_reservation: Option<LaneReservation>,
) {
	let Some(reservation) = lane_reservation else {
		return;
	};
	if let Some(slot) = scheduler.lane_slot_list.get_mut(reservation.lane_index)
		&& slot.active_work.as_ref() == Some(key)
	{
		slot.active_work = None;
	}
}

fn crash_message(outcome: WorkOutcome) -> Option<String> {
	match outcome {
		WorkOutcome::Crashed(message) => Some(message),
		WorkOutcome::Cancelled
		| WorkOutcome::Failed
		| WorkOutcome::Passed
		| WorkOutcome::Skipped
		| WorkOutcome::TimedOut => None,
	}
}

fn crashed_message(outcome: &WorkOutcome) -> Option<String> {
	crash_message(outcome.clone())
}

fn emit_work_finished(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	outcome: WorkOutcome,
	took: Duration,
) {
	scheduler
		.hook
		.work_finished(&key.job_id, &key.work_id, &outcome);
	scheduler.event_stream.emit(EventPayload::WorkFinished {
		job_id: key.job_id.clone(),
		outcome,
		took,
		work_id: key.work_id.clone(),
	});
}

fn mark_job_health(scheduler: &mut Scheduler<'_>, job_id: &crate::JobId, succeeded: bool) {
	if succeeded {
		return;
	}
	if let Some(job) = scheduler.job_map.get_mut(job_id) {
		job.health = JobHealth::Failed;
	}
}

fn mark_work_done(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	outcome: &WorkOutcome,
	took: Duration,
) -> Option<FinishedWork> {
	let job = scheduler.job_map.get_mut(&key.job_id)?;
	let work = job
		.work_runtime_list
		.iter_mut()
		.find(|work| work.unit.id() == &key.work_id)?;
	if work.phase == WorkPhase::Done {
		return None;
	}
	work.outcome = Some(outcome.clone());
	work.phase = WorkPhase::Done;
	work.took = took;
	work.wait_started_at = None;
	work.readiness_pending = false;
	work.readiness_ready = true;
	Some(FinishedWork {
		lanes: work.lane_reservation.take(),
		resources: work.resources.take(),
		stop_signal: work.stop_signal.take(),
		stop_switch: work.stop_switch.take(),
		unit: work.unit.clone(),
	})
}

fn record_completed_work(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	failed: bool,
	succeeded: bool,
) {
	let elapsed = scheduler.elapsed();
	scheduler.progress.record_finished(failed, elapsed);
	mark_job_health(scheduler, &key.job_id, succeeded);
	if scheduler
		.job_map
		.get(&key.job_id)
		.is_some_and(|job| job.lane_release_requested)
	{
		release_every_idle_lane(scheduler, &key.job_id);
	}
}

fn release_work_resource(
	scheduler: &mut Scheduler<'_>,
	job_id: &crate::JobId,
	resources: WorkHolding,
) {
	for held in resources.guard_list {
		let HeldResource { guard, request } = held;
		drop(guard);
		scheduler.event_stream.emit(EventPayload::ResourceReleased {
			job_id: job_id.clone(),
			request,
		});
	}
	if let Some(grant) = resources.grant {
		drop(grant);
	}
	wake_waiting_resource(scheduler);
}

fn remove_pending_future(scheduler: &mut Scheduler<'_>, key: &WorkKey) {
	drop(scheduler.acquire_map.remove(key));
	drop(scheduler.readiness_map.remove(key));
	drop(scheduler.running_map.remove(key));
}

fn stop_work(stop_switch: Option<StopSwitch>, stop_signal: Option<StopSignal>) {
	if let Some(switch) = stop_switch {
		switch.stop();
	}
	drop(stop_signal);
}
