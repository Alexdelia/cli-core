use crate::scheduler::dispatch::lane::{acquire_lane, release_work_lane};
use crate::scheduler::dispatch::{release_every_idle_lane, release_every_lane};
use crate::scheduler::job_state::{HeldLane, JobPhase, LaneReservation};
use crate::scheduler::runner::Scheduler;
use crate::scheduler::test_support::{SchedulerRig, insert_job, work_key};
use crate::{EventPayload, JobId, LaneId, WorkId};

fn hold_lane_zero(scheduler: &mut Scheduler<'_>) {
	scheduler.update_job(&JobId::new("job"), |job| {
		job.held_lane_list.push(HeldLane {
			lane_index: 0,
			last_work_id: WorkId::new("a"),
		});
	});
}

fn reservation(acquired_new: bool, lane_index: usize) -> LaneReservation {
	LaneReservation {
		acquired_new,
		lane_index,
	}
}

fn lane_zero_released(work_id: &str) -> EventPayload {
	EventPayload::LaneReleased {
		job_id: JobId::new("job"),
		lane_id: LaneId::new("lane-0"),
		work_id: WorkId::new(work_id),
	}
}

#[test]
fn a_busy_lane_is_not_acquired() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a", "b"], JobPhase::RunningWork);
	scheduler.lane_slot_list[0].active_work = Some(work_key("job", "b"));
	let job_id = JobId::new("job");
	assert_eq!(
		acquire_lane(&mut scheduler, &job_id, &work_key("job", "a"), 0),
		None
	);
}

#[test]
fn reacquiring_an_owned_lane_without_a_held_entry_keeps_the_job_unchanged() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a"], JobPhase::RunningWork);
	let job_id = JobId::new("job");
	scheduler.lane_slot_list[0].owner_job = Some(job_id.clone());
	assert_eq!(
		acquire_lane(&mut scheduler, &job_id, &work_key("job", "a"), 0),
		Some(reservation(false, 0))
	);
	assert!(scheduler.job_map[&job_id].held_lane_list.is_empty());
}

#[test]
fn releasing_lanes_of_an_unknown_job_or_slot_changes_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	release_every_idle_lane(&mut scheduler, &JobId::new("absent"));
	release_work_lane(&mut scheduler, &work_key("job", "a"), reservation(true, 5));
	drop(scheduler);
	assert_eq!(rig.payload_list(), Vec::<&EventPayload>::new());
}

#[test]
fn a_reused_lane_busy_with_another_work_stays_owned() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a", "b"], JobPhase::RunningWork);
	let job_id = JobId::new("job");
	scheduler.lane_slot_list[0].owner_job = Some(job_id.clone());
	scheduler.lane_slot_list[0].active_work = Some(work_key("job", "b"));
	release_work_lane(&mut scheduler, &work_key("job", "a"), reservation(false, 0));
	release_work_lane(&mut scheduler, &work_key("job", "a"), reservation(true, 0));
	assert_eq!(scheduler.lane_slot_list[0].owner_job, Some(job_id));
}

#[test]
fn a_lane_owned_by_another_job_is_not_released() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a"], JobPhase::RunningWork);
	hold_lane_zero(&mut scheduler);
	scheduler.lane_slot_list[0].owner_job = Some(JobId::new("other"));
	release_every_lane(&mut scheduler, &JobId::new("job"));
	assert_eq!(
		scheduler.lane_slot_list[0].owner_job,
		Some(JobId::new("other"))
	);
}

#[test]
fn a_lane_released_without_a_held_entry_names_an_unknown_work() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a"], JobPhase::RunningWork);
	scheduler.lane_slot_list[0].owner_job = Some(JobId::new("job"));
	scheduler.lane_slot_list[0].active_work = Some(work_key("job", "a"));
	release_work_lane(&mut scheduler, &work_key("job", "a"), reservation(true, 0));
	drop(scheduler);
	assert_eq!(rig.payload_list(), [&lane_zero_released("unknown")]);
}

#[test]
fn a_lane_index_outside_the_slots_is_neither_acquired_nor_released() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &["a"], JobPhase::RunningWork);
	let job_id = JobId::new("job");
	assert_eq!(
		acquire_lane(&mut scheduler, &job_id, &work_key("job", "a"), 5),
		None
	);
	scheduler.update_job(&job_id, |job| {
		job.held_lane_list.push(HeldLane {
			lane_index: 5,
			last_work_id: WorkId::new("a"),
		});
	});
	release_every_idle_lane(&mut scheduler, &job_id);
	release_every_lane(&mut scheduler, &job_id);
	drop(scheduler);
	assert_eq!(rig.payload_list(), Vec::<&EventPayload>::new());
}
