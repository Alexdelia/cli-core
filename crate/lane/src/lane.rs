use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::LaneId;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Lane {
	environment: BTreeMap<String, String>,
	id: LaneId,
	marker: String,
}

impl Lane {
	#[must_use]
	pub const fn environment(&self) -> &BTreeMap<String, String> {
		&self.environment
	}

	#[must_use]
	pub const fn id(&self) -> &LaneId {
		&self.id
	}

	#[must_use]
	pub fn marker(&self) -> &str {
		&self.marker
	}

	#[must_use]
	pub fn new<Marker>(id: LaneId, marker: Marker) -> Self
	where
		Marker: Into<String>,
	{
		Self {
			environment: BTreeMap::new(),
			id,
			marker: marker.into(),
		}
	}

	#[must_use]
	pub fn with_environment(mut self, key: String, value: String) -> Self {
		drop(self.environment.insert(key, value));
		self
	}
}
