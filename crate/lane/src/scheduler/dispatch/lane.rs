use crate::scheduler::job_state::{HeldLane, LaneReservation, LaneSlot, WorkKey};
use crate::scheduler::runner::Scheduler;
use crate::{EventPayload, JobId, Lane, WorkConstraint, WorkId, WorkUnit};

pub(crate) fn acquire_lane(
	scheduler: &mut Scheduler<'_>,
	job_id: &JobId,
	work_key: &WorkKey,
	lane_index: usize,
) -> Option<LaneReservation> {
	let acquired_new = {
		let slot = scheduler.lane_slot_list.get_mut(lane_index)?;
		if slot.active_work.is_some() {
			return None;
		}
		let acquired_new = slot.owner_job.as_ref() != Some(job_id);
		if acquired_new {
			slot.owner_job = Some(job_id.clone());
		}
		slot.active_work = Some(work_key.clone());
		acquired_new
	};
	let lane = scheduler.lane_slot_list.get(lane_index)?.lane.clone();
	if acquired_new {
		if let Some(job) = scheduler.job_map.get_mut(job_id) {
			job.held_lane_list.push(HeldLane {
				lane_index,
				last_work_id: work_key.work_id.clone(),
			});
		}
		scheduler.event_stream.emit(EventPayload::LaneAcquired {
			job_id: job_id.clone(),
			lane_id: lane.id().clone(),
			work_id: work_key.work_id.clone(),
		});
		scheduler.hook.lane_acquired(job_id, &lane);
	} else {
		update_last_work_id(scheduler, job_id, lane_index, &work_key.work_id);
	}
	Some(LaneReservation {
		acquired_new,
		lane_index,
	})
}

pub(crate) fn choose_lane(
	scheduler: &Scheduler<'_>,
	job_id: &JobId,
	unit: &WorkUnit,
) -> Option<usize> {
	scheduler
		.lane_slot_list
		.iter()
		.enumerate()
		.find(|entry| {
			let slot = entry.1;
			slot.active_work.is_none()
				&& (slot.owner_job.is_none() || slot.owner_job.as_ref() == Some(job_id))
				&& affinity_matches(unit, slot)
		})
		.map(|entry| entry.0)
}

pub(crate) fn release_every_lane(scheduler: &mut Scheduler<'_>, job_id: &JobId) {
	let lane_index_list: Vec<usize> = scheduler.job_map.get(job_id).map_or_else(Vec::new, |job| {
		job.held_lane_list
			.iter()
			.map(|held| held.lane_index)
			.collect()
	});
	for lane_index in lane_index_list {
		release_lane(scheduler, job_id, lane_index);
	}
}

pub(crate) fn release_every_idle_lane(scheduler: &mut Scheduler<'_>, job_id: &JobId) {
	let Some(job) = scheduler.job_map.get(job_id) else {
		return;
	};
	let lane_index_list: Vec<usize> = job
		.held_lane_list
		.iter()
		.filter_map(|held| {
			let lane_slot = scheduler.lane_slot_list.get(held.lane_index)?;
			(lane_slot.owner_job.as_ref() == Some(job_id) && lane_slot.active_work.is_none())
				.then_some(held.lane_index)
		})
		.collect();
	for lane_index in lane_index_list {
		release_lane(scheduler, job_id, lane_index);
	}
}

pub(crate) fn release_work_lane(
	scheduler: &mut Scheduler<'_>,
	key: &WorkKey,
	reservation: LaneReservation,
) {
	let Some(slot) = scheduler.lane_slot_list.get_mut(reservation.lane_index) else {
		return;
	};
	if slot.active_work.as_ref() == Some(key) {
		slot.active_work = None;
	}
	if !reservation.acquired_new {
		return;
	}
	let idle = scheduler
		.lane_slot_list
		.get(reservation.lane_index)
		.is_some_and(|candidate_slot| {
			candidate_slot.owner_job.as_ref() == Some(&key.job_id)
				&& candidate_slot.active_work.is_none()
		});
	if idle {
		release_lane(scheduler, &key.job_id, reservation.lane_index);
	}
}

fn affinity_matches(unit: &WorkUnit, slot: &LaneSlot) -> bool {
	let mut has_affinity = false;
	for constraint in unit.constraint_list() {
		if let WorkConstraint::Affinity(marker) = constraint.clone() {
			has_affinity = true;
			if slot.lane.marker() == marker {
				return true;
			}
		}
	}
	!has_affinity
}

fn detach_lane(
	scheduler: &mut Scheduler<'_>,
	job_id: &JobId,
	lane_index: usize,
) -> Option<(Lane, WorkId)> {
	let lane = {
		let slot = scheduler.lane_slot_list.get_mut(lane_index)?;
		if slot.owner_job.as_ref() != Some(job_id) {
			return None;
		}
		slot.owner_job = None;
		slot.active_work = None;
		slot.lane.clone()
	};
	let last_work_id = scheduler
		.job_map
		.get_mut(job_id)
		.and_then(|job| {
			let held_lane = job
				.held_lane_list
				.iter()
				.find(|held| held.lane_index == lane_index)?;
			let last_work_id = held_lane.last_work_id.clone();
			job.held_lane_list
				.retain(|held| held.lane_index != lane_index);
			Some(last_work_id)
		})
		.unwrap_or_else(|| WorkId::new("unknown"));
	Some((lane, last_work_id))
}

fn release_lane(scheduler: &mut Scheduler<'_>, job_id: &JobId, lane_index: usize) {
	let Some((lane, last_work_id)) = detach_lane(scheduler, job_id, lane_index) else {
		return;
	};
	scheduler.event_stream.emit(EventPayload::LaneReleased {
		job_id: job_id.clone(),
		lane_id: lane.id().clone(),
		work_id: last_work_id,
	});
	scheduler.hook.lane_released(job_id, &lane);
}

fn update_last_work_id(
	scheduler: &mut Scheduler<'_>,
	job_id: &JobId,
	lane_index: usize,
	work_id: &WorkId,
) {
	if let Some(job) = scheduler.job_map.get_mut(job_id)
		&& let Some(held) = job
			.held_lane_list
			.iter_mut()
			.find(|held| held.lane_index == lane_index)
	{
		held.last_work_id = work_id.clone();
	}
}
