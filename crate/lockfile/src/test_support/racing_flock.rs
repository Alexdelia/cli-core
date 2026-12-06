use std::cell::Cell;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use rustix::fs::{FlockOperation, flock};
use rustix::io;

use crate::FlockCall;

pub(crate) struct RacingFlock {
	path: PathBuf,
	raced: Cell<bool>,
}

impl RacingFlock {
	pub(crate) fn new(path: &Path) -> Self {
		Self {
			path: path.to_path_buf(),
			raced: Cell::new(false),
		}
	}

	fn race(&self) {
		fs::remove_file(&self.path).unwrap();
		drop(File::create(&self.path).unwrap());
	}

	pub(crate) fn raced(&self) -> bool {
		self.raced.get()
	}
}

impl FlockCall for RacingFlock {
	fn flock(&self, file: &File, operation: FlockOperation) -> io::Result<()> {
		if !self.raced.replace(true) {
			self.race();
		}
		flock(file, operation)
	}
}
