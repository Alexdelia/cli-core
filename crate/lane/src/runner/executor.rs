use std::time::Duration;

use futures::future::LocalBoxFuture;
use pipeline::StopSignal;

use crate::scheduler::WorkOutcome;
use crate::{JobId, Lane, RunId, WorkId, WorkUnit};

#[derive(Clone, Debug)]
pub struct WorkContext {
	job_id: JobId,
	lane: Option<Lane>,
	run_id: RunId,
	stop: StopSignal,
	work_unit: WorkUnit,
}

impl WorkContext {
	#[must_use]
	pub const fn job_id(&self) -> &JobId {
		&self.job_id
	}

	#[must_use]
	pub const fn lane(&self) -> Option<&Lane> {
		self.lane.as_ref()
	}

	#[must_use]
	pub const fn new(
		run_id: RunId,
		job_id: JobId,
		work_unit: WorkUnit,
		lane: Option<Lane>,
		stop: StopSignal,
	) -> Self {
		Self {
			job_id,
			lane,
			run_id,
			stop,
			work_unit,
		}
	}

	#[must_use]
	pub const fn run_id(&self) -> &RunId {
		&self.run_id
	}

	#[must_use]
	pub const fn stop(&self) -> &StopSignal {
		&self.stop
	}

	#[must_use]
	pub const fn work_id(&self) -> &WorkId {
		self.work_unit.id()
	}

	#[must_use]
	pub const fn work_unit(&self) -> &WorkUnit {
		&self.work_unit
	}
}

pub trait WorkExecutor {
	fn execute(&self, context: WorkContext) -> LocalBoxFuture<'_, WorkOutcome>;
}

pub trait SessionHook {
	fn job_finished(&self, _job_id: &JobId, _success: bool, _took: Duration) {}

	fn job_started(&self, _job_id: &JobId) {}

	fn lane_acquired(&self, _job_id: &JobId, _lane: &Lane) {}

	fn lane_released(&self, _job_id: &JobId, _lane: &Lane) {}

	fn warning(&self, _message: &str) {}

	fn work_finished(&self, _job_id: &JobId, _work_id: &WorkId, _outcome: &WorkOutcome) {}

	fn work_started(&self, _job_id: &JobId, _work_id: &WorkId, _lane: Option<&Lane>) {}
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NoopSessionHook;

impl SessionHook for NoopSessionHook {}
