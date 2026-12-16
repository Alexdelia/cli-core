use std::time::Duration;

use pipeline::StopSignal;

use crate::scheduler::completion::{WorkOutcome, finish_work};
use crate::scheduler::dispatch::work::state::work_runtime_mut;
use crate::scheduler::job_state::{WorkKey, WorkPhase};
use crate::scheduler::readiness_state::{ReadinessError, ReadinessMessage, wait_future};
use crate::scheduler::runner::{Scheduler, refresh_progress};
use crate::{EventPayload, JobId, Readiness, ReadinessState, WorkUnit};

pub(crate) fn handle_readiness(scheduler: &mut Scheduler<'_>, message: ReadinessMessage) {
	let key = message.key;
	let job_id = key.job_id.clone();
	match message.result {
		Ok(readiness) => mark_readiness_ready(scheduler, &key, job_id, readiness),
		Err(error) => handle_readiness_error(scheduler, &key, job_id, error),
	}
}

pub(crate) fn readiness_continue(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	unit: &WorkUnit,
) -> bool {
	let Some(readiness) = unit.readiness().cloned() else {
		return true;
	};
	match readiness.state().clone() {
		ReadinessState::Failed(reason) => {
			let failed_state = failed_readiness(scheduler, key, &reason);
			scheduler.event_stream.emit(EventPayload::Readiness {
				job_id: key.job_id.clone(),
				readiness: failed_state,
			});
			scheduler.event_stream.emit(EventPayload::Error {
				message: format!("readiness failed: {reason}"),
			});
			finish_work(scheduler, key, WorkOutcome::Failed, Duration::ZERO);
			false
		}
		ReadinessState::Ready => {
			if let Some(work) = work_runtime_mut(scheduler, key) {
				work.readiness_ready = true;
			}
			true
		}
		ReadinessState::Waiting => {
			let already_ready =
				work_runtime_mut(scheduler, key).is_some_and(|work| work.readiness_ready);
			if already_ready {
				return true;
			}
			schedule_readiness(scheduler, key, readiness);
			false
		}
	}
}

fn failed_readiness(scheduler: &mut Scheduler<'_>, key: &WorkKey, reason: &str) -> Readiness {
	let label = work_runtime_mut(scheduler, key)
		.and_then(|work| {
			work.unit
				.readiness()
				.map(|readiness| readiness.label().to_owned())
		})
		.unwrap_or_default();
	Readiness::failed(label, reason.to_owned())
}

fn handle_readiness_error(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	job_id: JobId,
	error: ReadinessError,
) {
	match error {
		ReadinessError::Cancelled => {
			finish_work(scheduler, key, WorkOutcome::Cancelled, Duration::ZERO);
		}
		ReadinessError::Failed(reason) => {
			let failed_state = failed_readiness(scheduler, key, &reason);
			scheduler.event_stream.emit(EventPayload::Readiness {
				job_id,
				readiness: failed_state,
			});
			scheduler.event_stream.emit(EventPayload::Error {
				message: format!("readiness failed: {reason}"),
			});
			finish_work(scheduler, key, WorkOutcome::Failed, Duration::ZERO);
		}
		ReadinessError::TimedOut => {
			finish_work(scheduler, key, WorkOutcome::TimedOut, Duration::ZERO);
		}
	}
}

fn mark_readiness_ready(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	job_id: JobId,
	readiness: Readiness,
) {
	{
		let Some(work) = work_runtime_mut(scheduler, key) else {
			return;
		};
		work.readiness_pending = false;
		work.readiness_ready = true;
		work.phase = WorkPhase::Queued;
		work.stop_signal = None;
		work.stop_switch = None;
		work.wait_started_at = None;
	}
	scheduler
		.event_stream
		.emit(EventPayload::Readiness { job_id, readiness });
}

fn schedule_readiness(scheduler: &mut Scheduler<'_>, key: &WorkKey, readiness: Readiness) {
	let (switch, signal) = StopSignal::pair();
	let elapsed = scheduler.elapsed();
	{
		let Some(work) = work_runtime_mut(scheduler, key) else {
			return;
		};
		work.phase = WorkPhase::WaitingReadiness;
		work.readiness_pending = true;
		work.stop_signal = Some(signal.clone());
		work.stop_switch = Some(switch);
		work.wait_started_at = Some(elapsed);
	}
	let pending_future = wait_future(
		scheduler.readiness_probe,
		scheduler.clock,
		key.clone(),
		readiness.clone(),
		signal,
		scheduler.timeout,
	);
	drop(scheduler.readiness_map.insert(key.clone(), pending_future));
	scheduler.event_stream.emit(EventPayload::WaitStarted {
		job_id: key.job_id.clone(),
		readiness,
	});
	refresh_progress(scheduler);
}
