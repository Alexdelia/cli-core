use std::time::Duration;

use pipeline::{StopSignal, StopSwitch};

use crate::scheduler::resource_state::WorkResources;
use crate::{JobId, JobSpec, ResourceGuard, ResourceRequest, WorkId, WorkOutcome, WorkUnit};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EventFlag {
	Emitted,
	Pending,
}

#[derive(Debug)]
pub(crate) struct HeldLane {
	pub lane_index: usize,
	pub last_work_id: WorkId,
}

#[derive(Debug)]
pub(crate) struct HeldResource {
	pub guard: ResourceGuard,
	pub request: ResourceRequest,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum JobHealth {
	Failed,
	Healthy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum JobPhase {
	Completed,
	RunningChildren,
	RunningWork,
	WaitingParent,
	WaitingResources,
}

#[derive(Debug)]
pub(crate) struct JobRuntime {
	pub before_work_flag: EventFlag,
	pub child_id_list: Vec<JobId>,
	pub child_job_list: Vec<JobSpec>,
	pub completed_child_count: usize,
	pub finish_flag: EventFlag,
	pub health: JobHealth,
	pub held_lane_list: Vec<HeldLane>,
	pub held_resource_list: Vec<HeldResource>,
	pub lane_release_requested: bool,
	pub parent_id: Option<JobId>,
	pub phase: JobPhase,
	pub queued_started_at: Option<Duration>,
	pub spec: JobSpec,
	pub start_flag: EventFlag,
	pub started_at: Option<Duration>,
	pub work_runtime_list: Vec<WorkRuntime>,
}

impl JobRuntime {
	pub(crate) fn new(spec: JobSpec, parent_id: Option<JobId>) -> Self {
		let child_id_list = spec
			.child_job_list()
			.iter()
			.map(|child| child.id().clone())
			.collect();
		let child_job_list = spec.child_job_list().to_vec();
		let work_runtime_list = spec
			.work_unit_list()
			.iter()
			.cloned()
			.map(WorkRuntime::new)
			.collect();
		Self {
			before_work_flag: EventFlag::Pending,
			child_id_list,
			child_job_list,
			completed_child_count: 0,
			finish_flag: EventFlag::Pending,
			health: JobHealth::Healthy,
			held_lane_list: Vec::new(),
			held_resource_list: Vec::new(),
			lane_release_requested: false,
			parent_id,
			phase: JobPhase::WaitingParent,
			queued_started_at: None,
			spec,
			start_flag: EventFlag::Pending,
			started_at: None,
			work_runtime_list,
		}
	}
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LaneReservation {
	pub acquired_new: bool,
	pub lane_index: usize,
}

#[derive(Debug)]
pub(crate) struct LaneSlot {
	pub active_work: Option<WorkKey>,
	pub lane: crate::Lane,
	pub owner_job: Option<JobId>,
}

impl LaneSlot {
	pub(crate) const fn new(lane: crate::Lane) -> Self {
		Self {
			active_work: None,
			lane,
			owner_job: None,
		}
	}
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct WorkKey {
	pub job_id: JobId,
	pub work_id: WorkId,
}

impl WorkKey {
	pub(crate) const fn new(job_id: JobId, work_id: WorkId) -> Self {
		Self { job_id, work_id }
	}
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WorkPhase {
	Acquiring,
	Done,
	Queued,
	Running,
	WaitingReadiness,
	WaitingResource,
}

#[derive(Debug)]
pub(crate) struct WorkRuntime {
	pub lane_reservation: Option<LaneReservation>,
	pub outcome: Option<WorkOutcome>,
	pub phase: WorkPhase,
	pub readiness_pending: bool,
	pub readiness_ready: bool,
	pub resources: Option<WorkResources>,
	pub started_at: Option<Duration>,
	pub stop_signal: Option<StopSignal>,
	pub stop_switch: Option<StopSwitch>,
	pub took: Duration,
	pub unit: WorkUnit,
	pub wait_started_at: Option<Duration>,
}

impl WorkRuntime {
	pub(crate) const fn new(unit: WorkUnit) -> Self {
		Self {
			lane_reservation: None,
			outcome: None,
			phase: WorkPhase::Queued,
			readiness_pending: false,
			readiness_ready: false,
			resources: None,
			started_at: None,
			stop_signal: None,
			stop_switch: None,
			took: Duration::ZERO,
			unit,
			wait_started_at: None,
		}
	}
}
