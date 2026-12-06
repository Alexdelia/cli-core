use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Debug, PartialEq, Eq)]
pub struct RunIdError {
	pub rejected: String,
}

impl Display for RunIdError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		write!(f, "invalid run id \"{}\"", self.rejected.escape_debug())
	}
}

impl Error for RunIdError {}
