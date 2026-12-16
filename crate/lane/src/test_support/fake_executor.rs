use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use futures::future::LocalBoxFuture;

use crate::runner::{WorkContext, WorkExecutor};
use crate::test_support::fake_gate::FakeGate;
use crate::{WorkId, WorkOutcome};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum FakeTrace {
	Finished(WorkId, WorkOutcome),
	Started(WorkId, Option<crate::LaneId>),
}

#[derive(Clone, Debug, Default)]
struct FakeBehavior {
	gate: Option<Arc<FakeGate>>,
	outcome: Option<WorkOutcome>,
}

#[derive(Clone, Debug)]
pub(crate) struct FakeExecutor {
	behavior_map: Arc<Mutex<BTreeMap<WorkId, FakeBehavior>>>,
	trace: Arc<Mutex<Vec<FakeTrace>>>,
}

impl FakeExecutor {
	fn behavior(&self, work_id: &WorkId) -> FakeBehavior {
		lock_map(&self.behavior_map)
			.get(work_id)
			.cloned()
			.unwrap_or_default()
	}

	#[must_use]
	pub(crate) fn new() -> Self {
		Self {
			behavior_map: Arc::new(Mutex::new(BTreeMap::new())),
			trace: Arc::new(Mutex::new(Vec::new())),
		}
	}

	#[must_use]
	pub(crate) fn trace(&self) -> Vec<FakeTrace> {
		lock_map(&self.trace).clone()
	}

	fn update_behavior(&self, work_id: WorkId, update: impl FnOnce(&mut FakeBehavior)) {
		let mut behavior_map = lock_map(&self.behavior_map);
		let behavior = behavior_map.entry(work_id).or_default();
		update(behavior);
		drop(behavior_map);
	}

	#[must_use]
	pub(crate) fn with_gate(self, work_id: WorkId, gate: Arc<FakeGate>) -> Self {
		self.update_behavior(work_id, |behavior| behavior.gate = Some(gate));
		self
	}

	#[must_use]
	pub(crate) fn with_outcome(self, work_id: WorkId, outcome: WorkOutcome) -> Self {
		self.update_behavior(work_id, |behavior| behavior.outcome = Some(outcome));
		self
	}
}

impl WorkExecutor for FakeExecutor {
	fn execute(&self, context: WorkContext) -> LocalBoxFuture<'_, WorkOutcome> {
		let work_id = context.work_id().clone();
		let lane_id = context.lane().map(|lane| lane.id().clone());
		let behavior = self.behavior(&work_id);
		let trace = Arc::clone(&self.trace);
		Box::pin(async move {
			lock_map(&trace).push(FakeTrace::Started(work_id.clone(), lane_id));
			if let Some(gate) = behavior.gate {
				gate.enter();
				gate.wait_released().await;
			}
			let outcome = behavior.outcome.unwrap_or(WorkOutcome::Passed);
			lock_map(&trace).push(FakeTrace::Finished(work_id, outcome.clone()));
			outcome
		})
	}
}

fn lock_map<Value>(map: &Mutex<Value>) -> MutexGuard<'_, Value> {
	map.lock().unwrap_or_else(PoisonError::into_inner)
}
