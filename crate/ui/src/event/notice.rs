use serde::{Deserialize, Serialize};

use crate::prose::Prose;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub help: Option<Prose>,
	pub prose: Prose,
}

impl From<Prose> for Notice {
	fn from(prose: Prose) -> Self {
		Self { help: None, prose }
	}
}
