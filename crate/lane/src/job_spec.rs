use serde::{Deserialize, Serialize};

use crate::{Job, JobId, ReleasePoint, ResourceRequest, WorkUnit};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct JobSpec {
	child_job_list: Vec<Self>,
	job: Job,
	lane_required: bool,
	release_point_list: Vec<ReleasePoint>,
	resource_request_list: Vec<ResourceRequest>,
	work_unit_list: Vec<WorkUnit>,
}

impl JobSpec {
	#[must_use]
	pub fn child_job_list(&self) -> &[Self] {
		&self.child_job_list
	}

	#[must_use]
	pub const fn id(&self) -> &JobId {
		self.job.id()
	}

	#[must_use]
	pub const fn job(&self) -> &Job {
		&self.job
	}

	#[must_use]
	pub const fn lane_required(&self) -> bool {
		self.lane_required
	}

	#[must_use]
	pub fn name(&self) -> &str {
		self.job.name()
	}

	#[must_use]
	pub const fn new(job: Job) -> Self {
		Self {
			child_job_list: Vec::new(),
			job,
			lane_required: true,
			release_point_list: Vec::new(),
			resource_request_list: Vec::new(),
			work_unit_list: Vec::new(),
		}
	}

	#[must_use]
	pub fn release_point_list(&self) -> &[ReleasePoint] {
		&self.release_point_list
	}

	#[must_use]
	pub fn resource_request_list(&self) -> &[ResourceRequest] {
		&self.resource_request_list
	}

	#[must_use]
	pub fn with_child_job(mut self, child_job: Self) -> Self {
		self.child_job_list.push(child_job);
		self
	}

	#[must_use]
	pub fn with_release_point(mut self, release_point: ReleasePoint) -> Self {
		self.release_point_list.push(release_point);
		self
	}

	#[must_use]
	pub fn with_resource_request(mut self, resource_request: ResourceRequest) -> Self {
		self.resource_request_list.push(resource_request);
		self
	}

	#[must_use]
	pub fn with_work_unit(mut self, work_unit: WorkUnit) -> Self {
		self.work_unit_list.push(work_unit);
		self
	}

	#[must_use]
	pub const fn without_lane(mut self) -> Self {
		self.lane_required = false;
		self
	}

	#[must_use]
	pub fn work_unit_list(&self) -> &[WorkUnit] {
		&self.work_unit_list
	}
}
