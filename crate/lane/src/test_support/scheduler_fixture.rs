use std::io;

use clock::Clock;
use futures::future::LocalBoxFuture;
use pipeline::{Budget, Grant};

use crate::test_support::{FakeTrace, RecordingSink};
use crate::{
	Job, JobId, JobSpec, Lane, LaneId, NoopSessionHook, ResourceId, ResourceRequest, RunId, Runner,
	WorkExecutor, WorkId, WorkKind, WorkUnit,
};

static NOOP_HOOK: NoopSessionHook = NoopSessionHook;

#[derive(Debug)]
pub(crate) struct RefusingBudget;

impl Budget for RefusingBudget {
	fn acquire(&self, _weight: u32) -> LocalBoxFuture<'_, io::Result<Grant>> {
		Box::pin(async { Err(io::Error::other("budget closed")) })
	}
}

pub(crate) fn runner<'run>(
	run_id: &str,
	lane_list: Vec<Lane>,
	executor: &'run dyn WorkExecutor,
	clock: &'run dyn Clock,
	sink: &'run mut RecordingSink,
) -> Runner<'run> {
	Runner::new(
		RunId::new(run_id),
		lane_list,
		executor,
		clock,
		&NOOP_HOOK,
		sink,
	)
}

pub(crate) fn lane(id: &str, marker: &str) -> Lane {
	Lane::new(LaneId::new(id), marker)
}

pub(crate) fn job(id: &str) -> JobSpec {
	JobSpec::new(Job::new(JobId::new(id), id))
}

pub(crate) fn unit(id: &str) -> WorkUnit {
	WorkUnit::new(WorkId::new(id), id, WorkKind::Test, 1)
}

pub(crate) fn request(id: &str, amount: u32) -> ResourceRequest {
	ResourceRequest::new(ResourceId::new(id), amount)
}

pub(crate) fn has_started(trace: &[FakeTrace], id: &str) -> bool {
	trace
		.iter()
		.any(|entry| matches!(entry, FakeTrace::Started(work_id, _) if work_id.as_str() == id))
}

pub(crate) fn started_position(trace: &[FakeTrace], id: &str) -> Option<usize> {
	trace
		.iter()
		.position(|entry| matches!(entry, FakeTrace::Started(work_id, _) if work_id.as_str() == id))
}
