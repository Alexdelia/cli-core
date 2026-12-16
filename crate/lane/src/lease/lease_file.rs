use std::fmt;
use std::path::{Path, PathBuf};

use lockfile::LockFile;

use super::lease_holder::Holder;

#[derive(Debug)]
pub struct FileLease {
	holder: Holder,
	lock: Option<LockFile>,
	path: PathBuf,
}

impl FileLease {
	#[must_use]
	pub const fn holder(&self) -> &Holder {
		&self.holder
	}

	pub(super) const fn new(path: PathBuf, lock: LockFile, holder: Holder) -> Self {
		Self {
			holder,
			lock: Some(lock),
			path,
		}
	}

	#[must_use]
	pub fn path(&self) -> &Path {
		&self.path
	}

	pub fn release(mut self) {
		drop(self.lock.take());
	}
}

impl Drop for FileLease {
	fn drop(&mut self) {
		drop(self.lock.take());
	}
}

pub struct SharedLease {
	lock: Option<LockFile>,
}

impl SharedLease {
	pub(super) const fn new(lock: LockFile) -> Self {
		Self { lock: Some(lock) }
	}

	pub fn release(mut self) {
		drop(self.lock.take());
	}
}

impl fmt::Debug for SharedLease {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("SharedLease").finish_non_exhaustive()
	}
}

impl Drop for SharedLease {
	fn drop(&mut self) {
		drop(self.lock.take());
	}
}
