use std::fs::File;

use rustix::fs::{FlockOperation, flock};
use rustix::io;

pub trait FlockCall {
	fn flock(&self, file: &File, operation: FlockOperation) -> io::Result<()>;
}

#[derive(Clone, Copy, Debug)]
pub struct SystemFlock;

impl FlockCall for SystemFlock {
	fn flock(&self, file: &File, operation: FlockOperation) -> io::Result<()> {
		flock(file, operation)
	}
}
