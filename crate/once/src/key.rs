use std::fmt;

use serde::{Deserialize, Serialize};

use crate::ContentHash;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Key(ContentHash);

impl Key {
	pub(crate) const BYTE_COUNT: usize = ContentHash::BYTE_COUNT;

	pub(crate) const fn from_byte_array(byte_array: [u8; Self::BYTE_COUNT]) -> Self {
		Self(ContentHash::from_byte_array(byte_array))
	}

	pub(crate) const fn of_content(content: ContentHash) -> Self {
		Self(content)
	}

	#[must_use]
	pub fn parse(text: &str) -> Option<Self> {
		ContentHash::parse(text).map(Self)
	}

	pub(crate) const fn to_byte_array(self) -> [u8; Self::BYTE_COUNT] {
		self.0.to_byte_array()
	}
}

impl fmt::Display for Key {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		self.0.fmt(f)
	}
}
