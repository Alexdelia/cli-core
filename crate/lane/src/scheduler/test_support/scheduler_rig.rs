use std::collections::BTreeMap;
use std::time::Duration;

use pipeline::{DurationHistory, FailPolicy};

use crate::runner::{EventStream, ProgressState};
use crate::scheduler::job_state::{JobPhase, JobRuntime, LaneSlot, WorkKey, WorkPhase};
use crate::scheduler::resource_state::ResourceState;
use crate::scheduler::runner::Scheduler;
use crate::test_support::{FakeClock, FakeExecutor, RecordingSink, job, lane, unit};
use crate::{EventPayload, JobId, NoopSessionHook, RunId, WorkId};

static NOOP_HOOK: NoopSessionHook = NoopSessionHook;

#[derive(Debug)]
pub(crate) struct SchedulerRig {
	clock: FakeClock,
	executor: FakeExecutor,
	history: DurationHistory,
	sink: RecordingSink,
}

impl SchedulerRig {
	pub(crate) fn new() -> Self {
		Self {
			clock: FakeClock::new(),
			executor: FakeExecutor::new(),
			history: DurationHistory::default(),
			sink: RecordingSink::default(),
		}
	}

	pub(crate) fn payload_list(&self) -> Vec<&EventPayload> {
		self.sink.payload_list()
	}

	pub(crate) fn scheduler(&mut self, lane_count: usize) -> Scheduler<'_> {
		Scheduler {
			acquire_map: BTreeMap::new(),
			clock: &self.clock,
			event_stream: EventStream::new(
				RunId::new("run"),
				&self.clock,
				Duration::ZERO,
				&mut self.sink,
			),
			executor: &self.executor,
			fail_policy: FailPolicy::KeepGoing,
			failed: false,
			failed_fast: false,
			history: &mut self.history,
			hook: &NOOP_HOOK,
			job_map: BTreeMap::new(),
			lane_slot_list: (0..lane_count)
				.map(|index| {
					let label = format!("lane-{index}");
					LaneSlot::new(lane(&label, &label))
				})
				.collect(),
			prerequisite_map: BTreeMap::new(),
			progress: ProgressState::new(0, "unit/s"),
			readiness_map: BTreeMap::new(),
			readiness_probe: None,
			resource_state: ResourceState::new(),
			run_id: RunId::new("run"),
			running_map: BTreeMap::new(),
			stop_observed: false,
			timeout: None,
		}
	}
}

pub(crate) fn insert_job(
	scheduler: &mut Scheduler<'_>,
	job_id: &str,
	work_id_list: &[&str],
	phase: JobPhase,
) {
	let spec = work_id_list.iter().fold(job(job_id), |spec, work_id| {
		spec.with_work_unit(unit(work_id))
	});
	let mut runtime = JobRuntime::new(spec, None);
	runtime.phase = phase;
	drop(scheduler.job_map.insert(JobId::new(job_id), runtime));
}

pub(crate) fn work_key(job_id: &str, work_id: &str) -> WorkKey {
	WorkKey::new(JobId::new(job_id), WorkId::new(work_id))
}

pub(crate) fn work_phase(scheduler: &Scheduler<'_>, key: &WorkKey) -> Option<WorkPhase> {
	scheduler
		.job_map
		.get(&key.job_id)?
		.work_runtime_list
		.iter()
		.find(|work| work.unit.id() == &key.work_id)
		.map(|work| work.phase)
}

pub(crate) fn set_work_phase(scheduler: &mut Scheduler<'_>, key: &WorkKey, phase: WorkPhase) {
	scheduler.update_job(&key.job_id, |job| {
		for work in &mut job.work_runtime_list {
			if work.unit.id() == &key.work_id {
				work.phase = phase;
			}
		}
	});
}
