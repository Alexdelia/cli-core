use std::fs::{self, File, Metadata};
use std::io;
use std::os::unix::fs::{FileExt as _, MetadataExt as _};
use std::path::Path;

use rustix::fs::{FlockOperation, Mode, OFlags, open};

use crate::flock_call::{FlockCall, SystemFlock};

const PRIVATE_FILE_MODE: u32 = 0o600;

#[derive(Debug)]
pub struct LockFile {
	file: File,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMode {
	Create,
	Existing,
}

impl LockFile {
	pub fn exclusive(path: &Path) -> io::Result<Self> {
		Self::taken(
			path,
			OpenMode::Create,
			FlockOperation::LockExclusive,
			&SystemFlock,
		)
	}

	pub fn free_text(path: &Path) -> io::Result<Option<String>> {
		match Self::taken(
			path,
			OpenMode::Existing,
			FlockOperation::NonBlockingLockShared,
			&SystemFlock,
		) {
			Ok(lock) => io::read_to_string(&lock.file).map(Some),
			Err(error) if is_absent_or_held(&error) => Ok(None),
			Err(error) => Err(error),
		}
	}

	pub fn is_held(path: &Path) -> io::Result<bool> {
		Self::is_held_with(path, &SystemFlock)
	}

	pub(crate) fn is_held_with(path: &Path, flock_call: &dyn FlockCall) -> io::Result<bool> {
		match Self::taken(
			path,
			OpenMode::Existing,
			FlockOperation::NonBlockingLockShared,
			flock_call,
		) {
			Ok(_) => Ok(false),
			Err(error) => is_absent_or_held(&error)
				.then(|| error.kind() == io::ErrorKind::WouldBlock)
				.ok_or(error),
		}
	}

	pub fn remove_if_free(path: &Path) -> io::Result<bool> {
		Self::remove_if_free_with(path, &SystemFlock)
	}

	pub(crate) fn remove_if_free_with(path: &Path, flock_call: &dyn FlockCall) -> io::Result<bool> {
		match Self::taken(
			path,
			OpenMode::Existing,
			FlockOperation::NonBlockingLockExclusive,
			flock_call,
		) {
			Ok(lock) => {
				let removed = fs::remove_file(path).map(|()| true);
				drop(lock);
				removed
			}
			Err(error) if is_absent_or_held(&error) => Ok(false),
			Err(error) => Err(error),
		}
	}

	pub fn rewrite(&self, byte_list: &[u8]) -> io::Result<()> {
		self.file.set_len(0)?;
		self.file.write_all_at(byte_list, 0)
	}

	pub fn shared(path: &Path) -> io::Result<Self> {
		Self::taken(
			path,
			OpenMode::Create,
			FlockOperation::LockShared,
			&SystemFlock,
		)
	}

	pub fn taken(
		path: &Path,
		open_mode: OpenMode,
		operation: FlockOperation,
		flock_call: &dyn FlockCall,
	) -> io::Result<Self> {
		loop {
			if let Some(file) = locked_if_named(path, open_mode, operation, flock_call)? {
				return Ok(Self { file });
			}
		}
	}

	pub fn try_exclusive(path: &Path) -> io::Result<Option<Self>> {
		held_as_none(Self::taken(
			path,
			OpenMode::Create,
			FlockOperation::NonBlockingLockExclusive,
			&SystemFlock,
		))
	}

	pub fn try_shared(path: &Path) -> io::Result<Option<Self>> {
		held_as_none(Self::taken(
			path,
			OpenMode::Create,
			FlockOperation::NonBlockingLockShared,
			&SystemFlock,
		))
	}
}

pub(crate) fn held_as_none(result: io::Result<LockFile>) -> io::Result<Option<LockFile>> {
	match result {
		Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(None),
		other => other.map(Some),
	}
}

fn is_absent_or_held(error: &io::Error) -> bool {
	matches!(
		error.kind(),
		io::ErrorKind::NotFound | io::ErrorKind::WouldBlock
	)
}

pub fn open_lock(path: &Path, open_mode: OpenMode) -> io::Result<File> {
	let base_flag_list = OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOFOLLOW;
	let flag_list = match open_mode {
		OpenMode::Create => base_flag_list | OFlags::CREATE,
		OpenMode::Existing => base_flag_list,
	};
	open(path, flag_list, Mode::from_raw_mode(PRIVATE_FILE_MODE))
		.map(File::from)
		.map_err(io::Error::from)
}

fn locked_if_named(
	path: &Path,
	open_mode: OpenMode,
	operation: FlockOperation,
	flock_call: &dyn FlockCall,
) -> io::Result<Option<File>> {
	let file = open_lock(path, open_mode)?;
	flock_call
		.flock(&file, operation)
		.map_err(io::Error::from)?;
	file.metadata()
		.map(|locked| names_inode(path, &locked).then_some(file))
}

fn names_inode(path: &Path, locked: &Metadata) -> bool {
	fs::symlink_metadata(path)
		.is_ok_and(|named| named.dev() == locked.dev() && named.ino() == locked.ino())
}
