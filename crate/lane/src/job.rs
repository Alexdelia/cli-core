use serde::{Deserialize, Serialize};

use crate::JobId;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Job {
	id: JobId,
	name: String,
}

impl Job {
	#[must_use]
	pub const fn id(&self) -> &JobId {
		&self.id
	}

	#[must_use]
	pub fn name(&self) -> &str {
		&self.name
	}

	#[must_use]
	pub fn new<Name>(id: JobId, name: Name) -> Self
	where
		Name: Into<String>,
	{
		Self {
			id,
			name: name.into(),
		}
	}
}
