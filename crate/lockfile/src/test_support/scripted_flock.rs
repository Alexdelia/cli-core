use std::fs::File;

use rustix::fs::FlockOperation;
use rustix::io::{self, Errno};

use crate::FlockCall;

pub(crate) struct ScriptedFlock {
	pub errno: Errno,
}

impl FlockCall for ScriptedFlock {
	fn flock(&self, _file: &File, _operation: FlockOperation) -> io::Result<()> {
		Err(self.errno)
	}
}
