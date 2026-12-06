use std::collections::BTreeMap;

use clock::Clock;
use futures::future::LocalBoxFuture;

use crate::scheduler::Scheduler;
use crate::{Budget, FailPolicy, Graph, Job, TaskEnd, TaskId};

pub fn run_graph<'this>(
	graph: &'this Graph,
	job: &'this dyn Job,
	budget: &'this dyn Budget,
	clock: &'this dyn Clock,
	policy: FailPolicy,
) -> LocalBoxFuture<'this, BTreeMap<TaskId, TaskEnd>> {
	Box::pin(async move {
		let mut scheduler = Scheduler::new(graph, job, budget, clock, policy);
		scheduler.start_ready();
		while let Some(event) = scheduler.next_event().await {
			scheduler.handle(event);
			scheduler.start_ready();
		}
		scheduler.into_end_map()
	})
}
