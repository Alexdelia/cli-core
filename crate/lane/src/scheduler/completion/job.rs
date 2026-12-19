use std::time::Duration;

use crate::scheduler::completion::cleanup::{
	finish_job_event, release_every_resource, skip_job_tree,
};
use crate::scheduler::completion::outcome::WorkOutcome;
use crate::scheduler::dispatch::{apply_release_stage, start_job};
use crate::scheduler::job_state::{EventFlag, JobHealth, JobPhase, JobRuntime, WorkPhase};
use crate::scheduler::runner::Scheduler;
use crate::{EventPayload, JobId, JobSpec, ReleaseStage};

pub(crate) fn maybe_complete_job(scheduler: &mut Scheduler<'_>, job_id: &JobId) {
	let Some(job_phase) = scheduler.job_map.get(job_id).map(|job| job.phase) else {
		return;
	};
	match job_phase {
		JobPhase::Completed | JobPhase::WaitingParent | JobPhase::WaitingResources => {}
		JobPhase::RunningChildren => {
			let children_done = scheduler
				.job_map
				.get(job_id)
				.is_some_and(|job| job.completed_child_count >= job.child_id_list.len());
			if children_done {
				complete_job(scheduler, job_id);
			}
		}
		JobPhase::RunningWork => complete_running_work_phase(scheduler, job_id),
	}
}

fn complete_running_work_phase(scheduler: &mut Scheduler<'_>, job_id: &JobId) {
	let all_done = scheduler.job_map.get(job_id).is_some_and(|job| {
		job.work_runtime_list
			.iter()
			.all(|work| work.phase == WorkPhase::Done)
	});
	if !all_done {
		return;
	}
	apply_release_stage(scheduler, job_id, ReleaseStage::BeforeChildJob);
	let child_job_list = scheduler
		.job_map
		.get(job_id)
		.map_or_else(Vec::new, |job| job.child_job_list.clone());
	if scheduler.failed_fast || scheduler.stop_observed {
		for child_spec in &child_job_list {
			skip_job_tree(scheduler, child_spec, Some(job_id.clone()));
		}
		complete_job(scheduler, job_id);
		return;
	}
	if child_job_list.is_empty() {
		complete_job(scheduler, job_id);
		return;
	}
	launch_children(scheduler, job_id, child_job_list);
	maybe_complete_job(scheduler, job_id);
}

fn launch_children(scheduler: &mut Scheduler<'_>, job_id: &JobId, child_job_list: Vec<JobSpec>) {
	if let Some(parent_job) = scheduler.job_map.get_mut(job_id) {
		parent_job.phase = JobPhase::RunningChildren;
		parent_job.completed_child_count = 0;
	}
	for child_spec in child_job_list {
		let child_id = child_spec.id().clone();
		let child_runtime = JobRuntime::new(child_spec, Some(job_id.clone()));
		drop(scheduler.job_map.insert(child_id.clone(), child_runtime));
		start_job(scheduler, &child_id);
	}
}

pub(crate) fn complete_job(scheduler: &mut Scheduler<'_>, job_id: &JobId) {
	let Some(job_phase) = scheduler.job_map.get(job_id).map(|job| job.phase) else {
		return;
	};
	if job_phase == JobPhase::Completed {
		return;
	}
	apply_release_stage(scheduler, job_id, ReleaseStage::BeforeFinish);
	release_every_resource(scheduler, job_id);
	let elapsed = scheduler.elapsed();
	let Some(job) = scheduler.job_map.get_mut(job_id) else {
		return;
	};
	job.phase = JobPhase::Completed;
	let all_works_passed = job
		.work_runtime_list
		.iter()
		.all(|work| work.outcome.as_ref().is_some_and(WorkOutcome::success));
	let final_success = job.health == JobHealth::Healthy && all_works_passed;
	job.health = if final_success {
		JobHealth::Healthy
	} else {
		JobHealth::Failed
	};
	let took = job
		.started_at
		.map_or(Duration::ZERO, |started| elapsed.saturating_sub(started));
	let parent_id = job.parent_id.clone();
	finish_job_event(scheduler, job_id, final_success, took);
	if let Some(parent_job_id) = parent_id {
		notify_parent(scheduler, &parent_job_id, final_success);
	}
}

fn notify_parent(scheduler: &mut Scheduler<'_>, parent_id: &JobId, child_success: bool) {
	let running_children = scheduler
		.job_map
		.get(parent_id)
		.is_some_and(|job| job.phase == JobPhase::RunningChildren);
	if !running_children {
		return;
	}
	if let Some(parent_job) = scheduler.job_map.get_mut(parent_id) {
		if !child_success {
			parent_job.health = JobHealth::Failed;
		}
		parent_job.completed_child_count = parent_job.completed_child_count.saturating_add(1);
	}
	apply_release_stage(scheduler, parent_id, ReleaseStage::AfterChildJob);
	maybe_complete_job(scheduler, parent_id);
}

pub(crate) fn mark_job_started_event(scheduler: &mut Scheduler<'_>, job_id: &JobId) {
	let lane_id = scheduler.lane_slot_list.first().map_or_else(
		|| crate::LaneId::new("lane-0"),
		|slot| slot.lane.id().clone(),
	);
	let should_emit = scheduler.job_map.get_mut(job_id).is_some_and(|job| {
		if job.start_flag == EventFlag::Emitted {
			false
		} else {
			job.start_flag = EventFlag::Emitted;
			true
		}
	});
	if should_emit {
		scheduler.event_stream.emit(EventPayload::Started {
			job_id: job_id.clone(),
			lane_id,
		});
	}
}
