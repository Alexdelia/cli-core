use serde::{Deserialize, Serialize};

use crate::WorkId;

#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub enum WorkConstraint {
	Affinity(String),
	After(WorkId),
	Before(WorkId),
	Group(String),
	SingleInstance(String),
}
