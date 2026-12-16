use serde::{Deserialize, Serialize};

use crate::ResourceId;

#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct ResourceRequest {
	amount: u32,
	resource_id: ResourceId,
}

impl ResourceRequest {
	#[must_use]
	pub const fn amount(&self) -> u32 {
		self.amount
	}

	#[must_use]
	pub const fn new(resource_id: ResourceId, amount: u32) -> Self {
		Self {
			amount,
			resource_id,
		}
	}

	#[must_use]
	pub const fn resource_id(&self) -> &ResourceId {
		&self.resource_id
	}
}
