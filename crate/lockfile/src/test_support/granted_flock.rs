use std::fs::File;

use rustix::fs::FlockOperation;
use rustix::io;

use crate::FlockCall;

pub(crate) struct GrantedFlock;

impl FlockCall for GrantedFlock {
	fn flock(&self, _file: &File, _operation: FlockOperation) -> io::Result<()> {
		Ok(())
	}
}
