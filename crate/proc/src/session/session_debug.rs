use std::fmt::{self, Debug, Formatter};

use super::session_handle::Session;

impl Debug for Session<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("Session").finish_non_exhaustive()
	}
}
