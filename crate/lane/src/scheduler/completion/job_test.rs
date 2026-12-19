use crate::scheduler::completion::job::complete_job;
use crate::scheduler::completion::{mark_job_started_event, maybe_complete_job};
use crate::scheduler::job_state::JobPhase;
use crate::scheduler::test_support::{SchedulerRig, insert_job};
use crate::{EventPayload, JobId};

#[test]
fn completing_an_unknown_job_emits_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	maybe_complete_job(&mut scheduler, &JobId::new("absent"));
	complete_job(&mut scheduler, &JobId::new("absent"));
	drop(scheduler);
	assert_eq!(rig.payload_list(), Vec::<&EventPayload>::new());
}

#[test]
fn completing_a_completed_job_emits_nothing() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "job", &[], JobPhase::Completed);
	complete_job(&mut scheduler, &JobId::new("job"));
	drop(scheduler);
	assert_eq!(rig.payload_list(), Vec::<&EventPayload>::new());
}

#[test]
fn a_child_completing_while_its_parent_runs_work_leaves_the_parent_count() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(1);
	insert_job(&mut scheduler, "parent", &["a"], JobPhase::RunningWork);
	insert_job(&mut scheduler, "child", &[], JobPhase::RunningWork);
	scheduler.update_job(&JobId::new("child"), |child| {
		child.parent_id = Some(JobId::new("parent"));
	});
	complete_job(&mut scheduler, &JobId::new("child"));
	assert_eq!(
		scheduler.job_map[&JobId::new("parent")].completed_child_count,
		0
	);
	assert_eq!(
		scheduler.job_map[&JobId::new("child")].phase,
		JobPhase::Completed
	);
}

#[test]
fn a_job_started_without_lanes_names_the_default_lane() {
	let mut rig = SchedulerRig::new();
	let mut scheduler = rig.scheduler(0);
	insert_job(&mut scheduler, "job", &[], JobPhase::RunningWork);
	mark_job_started_event(&mut scheduler, &JobId::new("job"));
	drop(scheduler);
	assert!(rig.payload_list().into_iter().any(|payload| matches!(
		payload,
		EventPayload::Started { job_id: _job_id, lane_id } if lane_id.as_str() == "lane-0"
	)));
}
