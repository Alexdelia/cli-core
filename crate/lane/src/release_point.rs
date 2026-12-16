use serde::{Deserialize, Serialize};

use crate::ResourceId;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ReleaseStage {
	AfterChildJob,
	AfterWorkUnit,
	BeforeChildJob,
	BeforeFinish,
	BeforeWorkUnit,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ReleasePoint {
	resource_id: Option<ResourceId>,
	stage: ReleaseStage,
}

impl ReleasePoint {
	#[must_use]
	pub const fn at(stage: ReleaseStage) -> Self {
		Self {
			resource_id: None,
			stage,
		}
	}

	#[must_use]
	pub const fn resource(stage: ReleaseStage, resource_id: ResourceId) -> Self {
		Self {
			resource_id: Some(resource_id),
			stage,
		}
	}

	#[must_use]
	pub const fn resource_id(&self) -> Option<&ResourceId> {
		self.resource_id.as_ref()
	}

	#[must_use]
	pub const fn stage(&self) -> ReleaseStage {
		self.stage
	}
}
