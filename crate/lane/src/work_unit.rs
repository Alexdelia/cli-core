use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{Readiness, ResourceRequest, WorkConstraint, WorkId, WorkKind};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkUnit {
	constraint_list: Vec<WorkConstraint>,
	estimated_duration: Option<Duration>,
	id: WorkId,
	kind: WorkKind,
	name: String,
	readiness: Option<Readiness>,
	resource_request_list: Vec<ResourceRequest>,
	weight: u32,
}

impl WorkUnit {
	#[must_use]
	pub fn constraint_list(&self) -> &[WorkConstraint] {
		&self.constraint_list
	}

	#[must_use]
	pub const fn estimated_duration(&self) -> Option<Duration> {
		self.estimated_duration
	}

	#[must_use]
	pub const fn id(&self) -> &WorkId {
		&self.id
	}

	#[must_use]
	pub const fn kind(&self) -> WorkKind {
		self.kind
	}

	#[must_use]
	pub fn name(&self) -> &str {
		&self.name
	}

	#[must_use]
	pub fn new<Name>(id: WorkId, name: Name, kind: WorkKind, weight: u32) -> Self
	where
		Name: Into<String>,
	{
		Self {
			constraint_list: Vec::new(),
			estimated_duration: None,
			id,
			kind,
			name: name.into(),
			readiness: None,
			resource_request_list: Vec::new(),
			weight,
		}
	}

	#[must_use]
	pub const fn readiness(&self) -> Option<&Readiness> {
		self.readiness.as_ref()
	}

	#[must_use]
	pub fn resource_request_list(&self) -> &[ResourceRequest] {
		&self.resource_request_list
	}

	#[must_use]
	pub const fn weight(&self) -> u32 {
		self.weight
	}

	#[must_use]
	pub fn with_constraint(mut self, constraint: WorkConstraint) -> Self {
		self.constraint_list.push(constraint);
		self
	}

	#[must_use]
	pub const fn with_estimated_duration(mut self, duration: Duration) -> Self {
		self.estimated_duration = Some(duration);
		self
	}

	#[must_use]
	pub fn with_readiness(mut self, readiness: Readiness) -> Self {
		self.readiness = Some(readiness);
		self
	}

	#[must_use]
	pub fn with_resource_request(mut self, request: ResourceRequest) -> Self {
		self.resource_request_list.push(request);
		self
	}
}
