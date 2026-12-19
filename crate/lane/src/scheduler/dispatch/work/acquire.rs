use std::time::Duration;

use crate::runner::WorkContext;
use crate::scheduler::cancellation::execution_future;
use crate::scheduler::completion::{WorkOutcome, finish_work};
use crate::scheduler::dispatch::lane::release_work_lane;
use crate::scheduler::dispatch::work::state::work_runtime_mut;
use crate::scheduler::job_state::{WorkKey, WorkPhase};
use crate::scheduler::resource_state::{AcquireError, AcquireMessage, WorkHolding};
use crate::scheduler::runner::{Scheduler, refresh_progress};
use pipeline::StopSignal;

use crate::{EventPayload, Lane, WorkUnit};

pub(crate) fn handle_acquire(scheduler: &mut Scheduler<'_>, message: AcquireMessage) {
	let key = message.key;
	let job_id = key.job_id.clone();
	let work_id = key.work_id.clone();
	let acquired = match message.result {
		Ok(resources) => resources,
		Err(error) => {
			handle_acquire_error(scheduler, &key, error);
			return;
		}
	};
	let request_list: Vec<_> = acquired
		.guard_list
		.iter()
		.map(|held| held.request.clone())
		.collect();
	let Some((unit, lane, signal)) = store_resource_list(scheduler, &key, acquired) else {
		return;
	};
	for request in request_list {
		scheduler.event_stream.emit(EventPayload::ResourceAcquired {
			job_id: job_id.clone(),
			request,
		});
	}
	let lane_id = lane.as_ref().map(|candidate| candidate.id().clone());
	scheduler.event_stream.emit(EventPayload::WorkStarted {
		job_id: job_id.clone(),
		lane_id,
		work_id: work_id.clone(),
	});
	scheduler
		.hook
		.work_started(&job_id, &work_id, lane.as_ref());
	let context = WorkContext::new(scheduler.run_id.clone(), job_id, unit, lane, signal.clone());
	let execution = execution_future(
		scheduler.executor,
		scheduler.clock,
		context,
		key.clone(),
		signal,
		scheduler.timeout,
	);
	drop(scheduler.running_map.insert(key, execution));
	refresh_progress(scheduler);
}

pub(crate) fn wake_waiting_resource(scheduler: &mut Scheduler<'_>) {
	for job in scheduler.job_map.values_mut() {
		for work in &mut job.work_runtime_list {
			if work.phase == WorkPhase::WaitingResource {
				work.phase = WorkPhase::Queued;
			}
		}
	}
}

fn handle_acquire_error(scheduler: &mut Scheduler<'_>, key: &WorkKey, error: AcquireError) {
	match error {
		AcquireError::Cancelled => {
			finish_work(scheduler, key, WorkOutcome::Cancelled, Duration::ZERO);
		}
		AcquireError::Refused(message) => {
			scheduler.event_stream.emit(EventPayload::Error {
				message: format!("work resource refused: {message}"),
			});
			finish_work(scheduler, key, WorkOutcome::Failed, Duration::ZERO);
		}
		AcquireError::Unavailable => {
			wait_for_resource(scheduler, key);
		}
	}
}

fn store_resource_list(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	resources: WorkHolding,
) -> Option<(WorkUnit, Option<Lane>, StopSignal)> {
	let elapsed = scheduler.elapsed();
	let (lane_index, unit, signal) = {
		let work = work_runtime_mut(scheduler, key)?;
		if work.phase == WorkPhase::Done {
			return None;
		}
		let signal = work.stop_signal.clone()?;
		work.phase = WorkPhase::Running;
		work.resources = Some(resources);
		work.started_at = Some(elapsed);
		work.wait_started_at = None;
		let lane_index = work
			.lane_reservation
			.map(|reservation| reservation.lane_index);
		(lane_index, work.unit.clone(), signal)
	};
	let lane = lane_index.and_then(|index| {
		scheduler
			.lane_slot_list
			.get(index)
			.map(|slot| slot.lane.clone())
	});
	Some((unit, lane, signal))
}

fn wait_for_resource(scheduler: &mut Scheduler<'_>, key: &WorkKey) {
	let lane_reservation =
		work_runtime_mut(scheduler, key).and_then(|work| work.lane_reservation.take());
	if let Some(active_reservation) = lane_reservation {
		release_work_lane(scheduler, key, active_reservation);
	}
	let elapsed = scheduler.elapsed();
	{
		let Some(work) = work_runtime_mut(scheduler, key) else {
			return;
		};
		work.phase = WorkPhase::WaitingResource;
		work.stop_signal = None;
		work.stop_switch = None;
		work.wait_started_at = Some(elapsed);
	}
	refresh_progress(scheduler);
}
