use crate::scheduler::dispatch::lane::release_every_idle_lane;
use crate::scheduler::dispatch::work::wake_waiting_resource;
use crate::scheduler::job_state::{HeldResource, JobPhase};
use crate::scheduler::runner::Scheduler;
use crate::{EventPayload, JobId, ReleaseStage, ResourceId};

pub(crate) fn apply_release_stage(
	scheduler: &mut Scheduler<'_>,
	job_id: &JobId,
	stage: ReleaseStage,
) {
	let Some(current_job) = scheduler.job_map.get(job_id) else {
		return;
	};
	if current_job.phase == JobPhase::Completed {
		return;
	}
	let release_point_list = current_job.spec.release_point_list().to_vec();
	let mut release_lanes = false;
	for release_point in release_point_list {
		if release_point.stage() != stage {
			continue;
		}
		if let Some(resource_id) = release_point.resource_id().cloned() {
			release_resource(scheduler, job_id, &resource_id);
		} else {
			release_lanes = true;
		}
	}
	if release_lanes {
		if let Some(released_job) = scheduler.job_map.get_mut(job_id) {
			released_job.lane_release_requested = true;
		}
		release_every_idle_lane(scheduler, job_id);
	}
}

fn release_resource(scheduler: &mut Scheduler<'_>, job_id: &JobId, resource_id: &ResourceId) {
	let Some(job) = scheduler.job_map.get_mut(job_id) else {
		return;
	};
	let Some(index) = job
		.held_resource_list
		.iter()
		.position(|held| held.request.resource_id() == resource_id)
	else {
		return;
	};
	let held = job.held_resource_list.remove(index);
	let HeldResource { guard, request } = held;
	drop(guard);
	scheduler.event_stream.emit(EventPayload::ResourceReleased {
		job_id: job_id.clone(),
		request,
	});
	wake_waiting_resource(scheduler);
}
