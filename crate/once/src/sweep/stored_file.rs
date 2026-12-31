use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::os::unix::fs::MetadataExt as _;
use std::path::PathBuf;
use std::time::SystemTime;

use lockfile::{LockFile, OpenMode, SystemFlock};
use rustix::fs::FlockOperation;

use crate::place::{Area, TEMPORARY_PREFIX, absent_as_none};

const AREA_DEPTH: usize = 2;
const BLOCK_BYTE_COUNT: u64 = 512;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Fate {
	Gone,
	Held,
	Kept,
	Removed,
}

#[derive(Debug)]
pub(super) struct StoredFile {
	pub byte_count: u64,
	pub is_regular: bool,
	pub is_temporary: bool,
	pub modified: SystemTime,
	pub path: PathBuf,
}

impl StoredFile {
	fn current(&self) -> io::Result<Self> {
		fs::symlink_metadata(&self.path).map(|metadata| Self::listed(self.path.clone(), &metadata))
	}

	fn forget_crashed_run(&self, lock: Option<&LockFile>) {
		let flight_lock = lock.filter(|_| self.is_flight());
		let _: Option<()> = flight_lock.and_then(|held| held.rewrite(&[]).ok());
	}

	fn is_flight(&self) -> bool {
		self.path
			.components()
			.nth_back(AREA_DEPTH)
			.is_some_and(|area| area.as_os_str() == Area::Flight.dir_name())
	}

	pub(super) fn is_present(&self) -> bool {
		fs::symlink_metadata(&self.path).is_ok()
	}

	pub(super) fn listed(path: PathBuf, metadata: &Metadata) -> Self {
		Self {
			byte_count: metadata.blocks().saturating_mul(BLOCK_BYTE_COUNT),
			is_regular: metadata.is_file(),
			is_temporary: path.file_name().is_some_and(|name| {
				name.as_encoded_bytes()
					.starts_with(TEMPORARY_PREFIX.as_bytes())
			}),
			modified: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
			path,
		}
	}

	fn locked(&self) -> io::Result<Option<LockFile>> {
		if self.is_regular {
			LockFile::taken(
				&self.path,
				OpenMode::Existing,
				FlockOperation::NonBlockingLockExclusive,
				&SystemFlock,
			)
			.map(Some)
		} else {
			Ok(None)
		}
	}

	pub(super) fn remove_if(&self, is_expired: impl Fn(&Self) -> bool) -> io::Result<Fate> {
		if !is_expired(self) {
			return Ok(Fate::Kept);
		}
		let removal = self.locked().and_then(|lock| {
			let fate = self.remove_if_still(lock.as_ref(), is_expired);
			drop(lock);
			fate
		});
		match removal {
			Err(error) if error.kind() == ErrorKind::WouldBlock => Ok(Fate::Held),
			other => absent_as_none(other).map(|fate| fate.unwrap_or(Fate::Gone)),
		}
	}

	fn remove_if_still(
		&self,
		lock: Option<&LockFile>,
		is_expired: impl Fn(&Self) -> bool,
	) -> io::Result<Fate> {
		match self.current() {
			Ok(current) if is_expired(&current) => {
				self.forget_crashed_run(lock);
				fs::remove_file(&self.path).map(|()| Fate::Removed)
			}
			other => other.map(|_| Fate::Kept),
		}
	}
}
