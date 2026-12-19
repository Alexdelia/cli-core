use std::time::Duration;

use pipeline::StopSignal;

use crate::scheduler::cancellation::acquire_future;
use crate::scheduler::completion::{WorkOutcome, finish_work};
use crate::scheduler::dispatch::lane::{acquire_lane, choose_lane};
use crate::scheduler::dispatch::prerequisite::{
	PrerequisiteStatus, constraint_blocked, prerequisite_status,
};
use crate::scheduler::dispatch::work::readiness_continue;
use crate::scheduler::dispatch::work::state::{update_work, work_runtime_mut, work_snapshot};
use crate::scheduler::job_state::{WorkKey, WorkPhase};
use crate::scheduler::runner::{Scheduler, refresh_progress};
use crate::{JobId, WorkId};

pub(crate) fn dispatch_work(
	scheduler: &mut Scheduler<'_>,
	job_id: &JobId,
	work_id: &WorkId,
) -> bool {
	let key = WorkKey::new(job_id.clone(), work_id.clone());
	let Some((unit, lane_required)) = work_snapshot(scheduler, &key) else {
		return false;
	};
	match prerequisite_status(scheduler, &key) {
		PrerequisiteStatus::Blocked => {
			finish_work(scheduler, &key, WorkOutcome::Skipped, Duration::ZERO);
			return true;
		}
		PrerequisiteStatus::Waiting => return false,
		PrerequisiteStatus::Ready => {}
	}
	if constraint_blocked(scheduler, &unit) {
		return false;
	}
	if !readiness_continue(scheduler, &key, &unit) {
		return true;
	}
	let lane_index = if lane_required {
		Some(match choose_lane(scheduler, job_id, &unit) {
			Some(index) => index,
			None => return false,
		})
	} else {
		None
	};
	let reservation = lane_index.and_then(|index| acquire_lane(scheduler, job_id, &key, index));
	let (switch, signal) = StopSignal::pair();
	let elapsed = scheduler.elapsed();
	let work_signal = signal.clone();
	update_work(scheduler, &key, |work| {
		work.lane_reservation = reservation;
		work.phase = WorkPhase::Acquiring;
		work.readiness_pending = false;
		work.stop_switch = Some(switch);
		work.stop_signal = Some(work_signal);
		work.wait_started_at = Some(elapsed);
	});
	let resource_future = scheduler.resource_state.work_future(
		key.clone(),
		unit.resource_request_list().to_vec(),
		unit.weight(),
	);
	let pending_future = acquire_future(resource_future, key.clone(), signal);
	drop(scheduler.acquire_map.insert(key, pending_future));
	refresh_progress(scheduler);
	true
}

pub(crate) fn handle_running(scheduler: &mut Scheduler<'_>, key: &WorkKey, outcome: WorkOutcome) {
	let elapsed = scheduler.elapsed();
	let started_at = work_runtime_mut(scheduler, key).and_then(|work| work.started_at);
	let took = started_at.map_or(Duration::ZERO, |started| elapsed.saturating_sub(started));
	finish_work(scheduler, key, outcome, took);
}
