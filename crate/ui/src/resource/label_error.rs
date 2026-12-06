use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Debug, PartialEq, Eq)]
pub struct LabelError {
	pub rejected: String,
}

impl Display for LabelError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		write!(f, "invalid label \"{}\"", self.rejected.escape_debug())
	}
}

impl Error for LabelError {}
