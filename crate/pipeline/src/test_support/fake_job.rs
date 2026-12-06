use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use futures::future::LocalBoxFuture;

use crate::test_support::id;
use crate::{Estimate, Job, StopSignal, TaskId, WorkEnd};

#[derive(Clone, Copy)]
pub(crate) struct Script {
	cached: bool,
	elastic: bool,
	end: WorkEnd,
	estimate: Estimate,
	followed: bool,
	probe: Duration,
	work: Duration,
}

impl Script {
	pub(crate) fn cached(self) -> Self {
		Self {
			cached: true,
			..self
		}
	}

	pub(crate) fn elastic(self) -> Self {
		Self {
			elastic: true,
			..self
		}
	}

	fn ending(work_second: u64, end: WorkEnd) -> Self {
		Self {
			cached: false,
			elastic: false,
			end,
			estimate: Estimate::Unknown,
			followed: false,
			probe: Duration::ZERO,
			work: Duration::from_secs(work_second),
		}
	}

	pub(crate) fn estimated(self, estimate: Estimate) -> Self {
		Self { estimate, ..self }
	}

	pub(crate) fn fails(work_second: u64) -> Self {
		Self::ending(work_second, WorkEnd::Failed)
	}

	pub(crate) fn followed(self) -> Self {
		Self {
			followed: true,
			..self
		}
	}

	pub(crate) fn passes(work_second: u64) -> Self {
		Self::ending(work_second, WorkEnd::Passed)
	}

	pub(crate) fn probing(self, probe_second: u64) -> Self {
		Self {
			probe: Duration::from_secs(probe_second),
			..self
		}
	}
}

pub(crate) struct FakeJob {
	clock: SystemClock,
	estimate_log: RefCell<Vec<(TaskId, Duration)>>,
	held_log: RefCell<BTreeMap<TaskId, u32>>,
	script: BTreeMap<TaskId, Script>,
	start_log: RefCell<BTreeMap<TaskId, Duration>>,
}

impl FakeJob {
	pub(crate) fn clock(&self) -> &SystemClock {
		&self.clock
	}

	pub(crate) fn estimate_elapsed(&self, name: &str) -> Vec<Duration> {
		self.estimate_log
			.borrow()
			.iter()
			.filter(|entry| entry.0 == id(name))
			.map(|entry| entry.1)
			.collect()
	}

	pub(crate) fn held_by(&self, name: &str) -> Option<u32> {
		self.held_log.borrow().get(&id(name)).copied()
	}

	pub(crate) fn new(script_list: &[(&str, Script)]) -> Self {
		Self {
			clock: SystemClock::start(),
			estimate_log: RefCell::new(Vec::new()),
			held_log: RefCell::new(BTreeMap::new()),
			script: script_list
				.iter()
				.map(|&(name, script)| (id(name), script))
				.collect(),
			start_log: RefCell::new(BTreeMap::new()),
		}
	}

	pub(crate) fn started_at(&self, name: &str) -> Option<Duration> {
		self.start_log.borrow().get(&id(name)).copied()
	}
}

impl Job for FakeJob {
	fn estimate(&self, id: &TaskId, elapsed: Duration) -> Estimate {
		self.estimate_log.borrow_mut().push((id.clone(), elapsed));
		self.script[id].estimate
	}

	fn is_elastic(&self, id: &TaskId) -> bool {
		self.script.get(id).is_some_and(|script| script.elastic)
	}

	fn is_followed(&self, id: &TaskId) -> bool {
		self.script[id].followed
	}

	fn needs_slots(&self, id: &TaskId) -> LocalBoxFuture<'_, bool> {
		let script = self.script[id];
		Box::pin(async move {
			self.clock.sleep(script.probe).await;
			!script.cached
		})
	}

	fn run(&self, id: &TaskId, stop: StopSignal, held: u32) -> LocalBoxFuture<'_, WorkEnd> {
		let script = self.script[id];
		*self.held_log.borrow_mut().entry(id.clone()).or_default() = held;
		*self.start_log.borrow_mut().entry(id.clone()).or_default() = self.clock.elapsed();
		Box::pin(async move {
			tokio::select! {
				() = self.clock.sleep(script.work) => script.end,
				() = stop.stopped() => WorkEnd::Stopped,
			}
		})
	}
}
