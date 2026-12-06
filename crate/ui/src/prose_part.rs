use serde::{Deserialize, Serialize};

use crate::fragment::Fragment;
use crate::fragment_flag::FragmentFlag;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ProsePart {
	Fragment(Fragment),
	Text(String),
}

impl ProsePart {
	pub(crate) fn flag(self) -> Option<FragmentFlag> {
		match self {
			Self::Fragment(fragment) => Some(fragment.flag()),
			Self::Text(_) => None,
		}
	}

	pub(crate) fn redacted(self) -> Self {
		match self {
			Self::Fragment(fragment) => Self::Fragment(fragment.redacted()),
			Self::Text(text) => Self::Text(text),
		}
	}
}
