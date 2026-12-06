use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use rustix::fs::OFlags;

use crate::run_file_name::RUN_LOCK;

pub fn is_live(run_dir: &Path) -> io::Result<bool> {
	let opened = OpenOptions::new()
		.read(true)
		.custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits().cast_signed())
		.open(run_dir.join(RUN_LOCK));
	match opened {
		Ok(lock) => held(&lock),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
		Err(error) => Err(error),
	}
}

fn held(lock: &File) -> io::Result<bool> {
	lock.try_lock_shared().map_or_else(busy, |()| Ok(false))
}

pub(super) fn busy(failure: TryLockError) -> io::Result<bool> {
	match failure {
		TryLockError::WouldBlock => Ok(true),
		TryLockError::Error(error) => Err(error),
	}
}
