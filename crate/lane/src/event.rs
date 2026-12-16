use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::scheduler::WorkOutcome;
use crate::{JobId, LaneId, Progress, Readiness, ResourceRequest, RunId, WorkId};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Event {
	at: Duration,
	payload: EventPayload,
	run_id: RunId,
	sequence: u64,
}

impl Event {
	#[must_use]
	pub const fn at(&self) -> Duration {
		self.at
	}

	#[must_use]
	pub const fn new(run_id: RunId, sequence: u64, at: Duration, payload: EventPayload) -> Self {
		Self {
			at,
			payload,
			run_id,
			sequence,
		}
	}

	#[must_use]
	pub const fn payload(&self) -> &EventPayload {
		&self.payload
	}

	#[must_use]
	pub const fn run_id(&self) -> &RunId {
		&self.run_id
	}

	#[must_use]
	pub const fn sequence(&self) -> u64 {
		self.sequence
	}
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum EventPayload {
	Error {
		message: String,
	},
	Finished {
		job_id: JobId,
		success: bool,
		took: Duration,
	},
	LaneAcquired {
		job_id: JobId,
		lane_id: LaneId,
		work_id: WorkId,
	},
	LaneReleased {
		job_id: JobId,
		lane_id: LaneId,
		work_id: WorkId,
	},
	Progress {
		progress: Progress,
	},
	Queued {
		job_id: JobId,
	},
	Readiness {
		job_id: JobId,
		readiness: Readiness,
	},
	ResourceAcquired {
		job_id: JobId,
		request: ResourceRequest,
	},
	ResourceReleased {
		job_id: JobId,
		request: ResourceRequest,
	},
	Started {
		job_id: JobId,
		lane_id: LaneId,
	},
	Summary {
		progress: Progress,
	},
	WaitStarted {
		job_id: JobId,
		readiness: Readiness,
	},
	Warning {
		message: String,
	},
	WorkFinished {
		job_id: JobId,
		outcome: WorkOutcome,
		took: Duration,
		work_id: WorkId,
	},
	WorkQueued {
		job_id: JobId,
		work_id: WorkId,
	},
	WorkStarted {
		job_id: JobId,
		lane_id: Option<LaneId>,
		work_id: WorkId,
	},
}
