use std::collections::BTreeMap;
use std::time::Duration;

use clock::Clock;
use futures::future::LocalBoxFuture;
use pipeline::{DurationHistory, FailPolicy};

use crate::runner::{EventStream, ProgressState, SessionHook, WorkExecutor};
use crate::scheduler::cancellation::RunningMessage;
use crate::scheduler::job_state::{JobRuntime, LaneSlot, WorkKey, WorkPhase};
use crate::scheduler::readiness_state::{ReadinessMessage, ReadinessProbe};
use crate::scheduler::resource_state::{AcquireMessage, ResourceState};
use crate::{ActiveWork, EventPayload, JobId, WaitingWork};

pub(crate) struct Scheduler<'run> {
	pub acquire_map: BTreeMap<WorkKey, LocalBoxFuture<'run, AcquireMessage>>,
	pub clock: &'run dyn Clock,
	pub event_stream: EventStream<'run>,
	pub executor: &'run dyn WorkExecutor,
	pub fail_policy: FailPolicy,
	pub failed: bool,
	pub failed_fast: bool,
	pub history: &'run mut DurationHistory,
	pub hook: &'run dyn SessionHook,
	pub job_map: BTreeMap<JobId, JobRuntime>,
	pub lane_slot_list: Vec<LaneSlot>,
	pub prerequisite_map: BTreeMap<WorkKey, Vec<WorkKey>>,
	pub progress: ProgressState,
	pub readiness_map: BTreeMap<WorkKey, LocalBoxFuture<'run, ReadinessMessage>>,
	pub readiness_probe: Option<&'run dyn ReadinessProbe>,
	pub resource_state: ResourceState<'run>,
	pub run_id: crate::RunId,
	pub running_map: BTreeMap<WorkKey, LocalBoxFuture<'run, RunningMessage>>,
	pub stop_observed: bool,
	pub timeout: Option<Duration>,
}

impl Scheduler<'_> {
	pub(crate) fn elapsed(&self) -> Duration {
		self.event_stream.elapsed()
	}

	pub(crate) fn update_job(&mut self, job_id: &JobId, update: impl FnOnce(&mut JobRuntime)) {
		if let Some(job) = self.job_map.get_mut(job_id) {
			update(job);
		}
	}
}

pub(crate) fn refresh_progress(scheduler: &mut Scheduler<'_>) {
	let elapsed = scheduler.elapsed();
	let mut active_work_list = Vec::new();
	let mut waiting_work_list = Vec::new();
	for job in scheduler.job_map.values() {
		for work in &job.work_runtime_list {
			match work.phase {
				WorkPhase::Acquiring
				| WorkPhase::Queued
				| WorkPhase::WaitingReadiness
				| WorkPhase::WaitingResource => {
					let label = waiting_label(work.phase);
					let started_at = work.wait_started_at.unwrap_or(elapsed);
					waiting_work_list
						.push(WaitingWork::new(label, elapsed.saturating_sub(started_at)));
				}
				WorkPhase::Done => {}
				WorkPhase::Running => {
					let started_at = work.started_at.unwrap_or(elapsed);
					active_work_list.push(ActiveWork::new(
						work.unit.name().to_owned(),
						None,
						None,
						elapsed.saturating_sub(started_at),
					));
				}
			}
		}
	}
	scheduler
		.progress
		.refresh(elapsed, active_work_list, waiting_work_list);
	let snapshot = scheduler.progress.snapshot();
	scheduler
		.event_stream
		.emit(EventPayload::Progress { progress: snapshot });
}

const fn waiting_label(phase: WorkPhase) -> &'static str {
	match phase {
		WorkPhase::WaitingReadiness => "readiness",
		WorkPhase::Acquiring
		| WorkPhase::Done
		| WorkPhase::Queued
		| WorkPhase::Running
		| WorkPhase::WaitingResource => "queued",
	}
}
