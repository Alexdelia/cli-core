use std::borrow::Cow;

use serde::{Deserialize, Serialize};

const SEGMENT_SEPARATOR: char = '.';

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StyleKey(Cow<'static, str>);

impl StyleKey {
	#[must_use]
	pub fn as_str(&self) -> &str {
		&self.0
	}

	pub(crate) fn group(&self) -> &str {
		self.split().0
	}

	pub(crate) fn last_segment(&self) -> &str {
		self.split().1
	}

	#[must_use]
	pub const fn new(key: &'static str) -> Self {
		Self(Cow::Borrowed(key))
	}

	fn split(&self) -> (&str, &str) {
		self.0
			.rsplit_once(SEGMENT_SEPARATOR)
			.unwrap_or(("", &self.0))
	}
}
