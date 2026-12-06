use serde::{Deserialize, Serialize};

use crate::fragment::SECRET_PLACEHOLDER;
use crate::style_key::StyleKey;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Span {
	Mark { style: StyleKey },
	Pad { style: StyleKey },
	Prefix { style: StyleKey },
	Text { style: StyleKey, text: String },
}

impl Span {
	pub(crate) fn redacted(self) -> Self {
		match self {
			Self::Mark { style } => Self::Mark { style },
			Self::Pad { style } => Self::Pad { style },
			Self::Prefix { style } => Self::Prefix { style },
			Self::Text {
				style,
				text: _shown,
			} => Self::Text {
				style,
				text: SECRET_PLACEHOLDER.to_owned(),
			},
		}
	}

	#[must_use]
	pub fn text<T>(style: StyleKey, text: T) -> Self
	where
		T: Into<String>,
	{
		Self::Text {
			style,
			text: text.into(),
		}
	}
}
