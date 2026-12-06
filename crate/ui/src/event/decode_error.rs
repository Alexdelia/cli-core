use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Debug)]
pub struct DecodeError(serde_json::Error);

impl DecodeError {
	pub(super) const fn new(error: serde_json::Error) -> Self {
		Self(error)
	}
}

impl Display for DecodeError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		write!(f, "invalid record: {}", self.0)
	}
}

impl Error for DecodeError {}
