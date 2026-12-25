use std::fs;
use std::io;
use std::path::PathBuf;

use lockfile::LockFile;

use crate::slot_release::announce_release;

pub(crate) struct TurnTicket {
	lock: Option<LockFile>,
	number: u64,
	path: PathBuf,
}

impl TurnTicket {
	pub(crate) const fn number(&self) -> u64 {
		self.number
	}

	pub(crate) fn try_take(path: PathBuf, number: u64) -> io::Result<Option<Self>> {
		LockFile::try_exclusive(&path).map(|taken| {
			taken.map(|lock| Self {
				lock: Some(lock),
				number,
				path,
			})
		})
	}
}

impl Drop for TurnTicket {
	fn drop(&mut self) {
		let _: Option<()> = fs::remove_file(&self.path).ok();
		drop(self.lock.take());
		announce_release();
	}
}
