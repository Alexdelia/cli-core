use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use clock::Clock;
use futures::future::LocalBoxFuture;
use pipeline::{Budget, DurationHistory, FailPolicy, StopSignal};

use crate::runner::{EventSink, EventStream, ProgressState, SessionHook, WorkExecutor};
use crate::scheduler::dispatch::{build_prerequisite_map, collect_work};
use crate::scheduler::job_state::LaneSlot;
use crate::scheduler::readiness_state::ReadinessProbe;
use crate::scheduler::resource_state::ResourceState;
use crate::scheduler::runner::run_loop::run_loop;
use crate::scheduler::runner::scheduler::Scheduler;
use crate::{JobSpec, Lane, ResourcePool, RunId, RunReport};

pub struct Runner<'run> {
	budget: Option<&'run dyn Budget>,
	clock: &'run dyn Clock,
	executor: &'run dyn WorkExecutor,
	fail_policy: FailPolicy,
	history: DurationHistory,
	hook: &'run dyn SessionHook,
	lane_list: Vec<Lane>,
	pool_list: Vec<ResourcePool>,
	rate_unit: String,
	readiness_probe: Option<&'run dyn ReadinessProbe>,
	run_id: RunId,
	sink: &'run mut dyn EventSink,
	timeout: Option<Duration>,
}

impl<'run> Runner<'run> {
	#[must_use]
	pub const fn history(&self) -> &DurationHistory {
		&self.history
	}

	#[must_use]
	pub fn new(
		run_id: RunId,
		lane_list: Vec<Lane>,
		executor: &'run dyn WorkExecutor,
		clock: &'run dyn Clock,
		hook: &'run dyn SessionHook,
		sink: &'run mut dyn EventSink,
	) -> Self {
		Self {
			budget: None,
			clock,
			executor,
			fail_policy: FailPolicy::KeepGoing,
			history: DurationHistory::default(),
			hook,
			lane_list,
			pool_list: Vec::new(),
			rate_unit: "unit/s".to_owned(),
			readiness_probe: None,
			run_id,
			sink,
			timeout: None,
		}
	}

	pub fn run(&mut self, root: JobSpec, stop: StopSignal) -> LocalBoxFuture<'_, RunReport> {
		Box::pin(async move {
			let started_at = self.clock.elapsed();
			let mut key_map = BTreeMap::new();
			let mut entry_list = Vec::new();
			collect_work(&root, &mut key_map, &mut entry_list);
			let prerequisite_map = build_prerequisite_map(&key_map, &entry_list);
			let mut resource_state = ResourceState::new();
			if let Some(active_budget) = self.budget {
				resource_state.set_budget(active_budget);
			}
			for pool in &self.pool_list {
				resource_state.add_pool(pool.clone());
			}
			let progress = ProgressState::new(entry_list.len(), &self.rate_unit);
			let mut scheduler = Scheduler {
				acquire_map: BTreeMap::new(),
				clock: self.clock,
				event_stream: EventStream::new(
					self.run_id.clone(),
					self.clock,
					started_at,
					&mut *self.sink,
				),
				executor: self.executor,
				fail_policy: self.fail_policy,
				failed: false,
				failed_fast: false,
				history: &mut self.history,
				hook: self.hook,
				job_map: BTreeMap::new(),
				lane_slot_list: self
					.lane_list
					.clone()
					.into_iter()
					.map(LaneSlot::new)
					.collect(),
				prerequisite_map,
				progress,
				readiness_map: BTreeMap::new(),
				readiness_probe: self.readiness_probe,
				resource_state,
				run_id: self.run_id.clone(),
				running_map: BTreeMap::new(),
				stop_observed: false,
				timeout: self.timeout,
			};
			run_loop(&mut scheduler, root, stop).await
		})
	}

	#[must_use]
	pub fn with_budget(mut self, budget: &'run dyn Budget) -> Self {
		self.budget = Some(budget);
		self
	}

	#[must_use]
	pub const fn with_fail_policy(mut self, fail_policy: FailPolicy) -> Self {
		self.fail_policy = fail_policy;
		self
	}

	#[must_use]
	pub fn with_history(mut self, history: DurationHistory) -> Self {
		self.history = history;
		self
	}

	#[must_use]
	pub fn with_rate_unit<Unit>(mut self, rate_unit: Unit) -> Self
	where
		Unit: Into<String>,
	{
		self.rate_unit = rate_unit.into();
		self
	}

	#[must_use]
	pub fn with_readiness_probe(mut self, probe: &'run dyn ReadinessProbe) -> Self {
		self.readiness_probe = Some(probe);
		self
	}

	#[must_use]
	pub fn with_resource_pool(mut self, pool: ResourcePool) -> Self {
		self.pool_list.push(pool);
		self
	}

	#[must_use]
	pub const fn with_timeout(mut self, timeout: Duration) -> Self {
		self.timeout = Some(timeout);
		self
	}
}

impl fmt::Debug for Runner<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Runner")
			.field("run_id", &self.run_id)
			.field("lane_list", &self.lane_list)
			.finish_non_exhaustive()
	}
}
