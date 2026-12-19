use std::time::Duration;

use crate::scheduler::completion::finish_work;
use crate::scheduler::job_state::{HeldLane, JobPhase, LaneReservation};
use crate::scheduler::runner::Scheduler;
use crate::scheduler::test_support::{SchedulerRig, insert_job, work_key};
use crate::{EventPayload, JobId, WorkId, WorkOutcome};

fn reserve_lane_zero(scheduler: &mut Scheduler<'_>, work_id: &str) {
	scheduler.update_job(&JobId::new("job"), |job| {
		for work in &mut job.work_runtime_list {
			if work.unit.id().as_str() == work_id {
				work.lane_reservation = Some(LaneReservation {
					acquired_new: false,
					lane_index: 0,
				});
			}
		}
	});
}

#[test]
fn finishing_a_work_twice_keeps_the_first_outcome() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a", "b"], JobPhase::RunningWork);
	finish_work(
		&mut scheduler,
		&work_key("job", "a"),
		WorkOutcome::Passed,
		Duration::ZERO,
	);
	finish_work(
		&mut scheduler,
		&work_key("job", "a"),
		WorkOutcome::Failed,
		Duration::ZERO,
	);
	let outcome = scheduler.job_map[&JobId::new("job")].work_runtime_list[0]
		.outcome
		.clone();
	assert_eq!(outcome, Some(WorkOutcome::Passed));
}

#[test]
fn finishing_a_work_leaves_a_lane_busy_with_another_work() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a", "b"], JobPhase::RunningWork);
	reserve_lane_zero(&mut scheduler, "a");
	scheduler.lane_slot_list[0].active_work = Some(work_key("job", "b"));
	finish_work(
		&mut scheduler,
		&work_key("job", "a"),
		WorkOutcome::Passed,
		Duration::ZERO,
	);
	assert_eq!(
		scheduler.lane_slot_list[0].active_work,
		Some(work_key("job", "b"))
	);
}

#[test]
fn a_job_asking_lane_release_frees_its_idle_lane_when_a_work_finishes() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a", "b"], JobPhase::RunningWork);
	scheduler.update_job(&JobId::new("job"), |job| {
		job.lane_release_requested = true;
		job.held_lane_list.push(HeldLane {
			lane_index: 0,
			last_work_id: WorkId::new("a"),
		});
	});
	scheduler.lane_slot_list[0].owner_job = Some(JobId::new("job"));
	finish_work(
		&mut scheduler,
		&work_key("job", "a"),
		WorkOutcome::Passed,
		Duration::ZERO,
	);
	assert_eq!(scheduler.lane_slot_list[0].owner_job, None);
}

#[test]
fn finishing_an_unknown_job_or_work_emits_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a"], JobPhase::RunningWork);
	finish_work(
		&mut scheduler,
		&work_key("absent", "a"),
		WorkOutcome::Passed,
		Duration::ZERO,
	);
	finish_work(
		&mut scheduler,
		&work_key("job", "ghost"),
		WorkOutcome::Passed,
		Duration::ZERO,
	);
	drop(scheduler);
	assert_eq!(rig.payload_list(), Vec::<&EventPayload>::new());
}
