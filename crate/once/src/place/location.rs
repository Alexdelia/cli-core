use std::fs::{self, DirBuilder, File};
use std::io::{self, ErrorKind};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use lockfile::{FlockCall, LockFile, OpenMode};
use rustix::fs::FlockOperation;

use super::absence::absent_as_none;
use super::age::refresh_if_old;
use super::area::Area;
use super::atomic_file::replace;
use super::bounded_read::read_bounded;
use super::regular_file::open_regular;
use super::seal::{CONTENT_LIMIT, sealed, unsealed};
use crate::Key;

const PRIVATE_DIR_MODE: u32 = 0o700;
const STORE_LEVEL_COUNT: usize = 3;

#[derive(Clone, Debug)]
pub(crate) struct Place {
	path: PathBuf,
	shard: PathBuf,
}

impl Place {
	fn create_dir(&self) -> io::Result<()> {
		if self.is_linked() {
			return Err(ErrorKind::NotADirectory.into());
		}
		DirBuilder::new()
			.recursive(true)
			.mode(PRIVATE_DIR_MODE)
			.create(&self.shard)
	}

	pub(crate) fn exclusive(&self) -> io::Result<LockFile> {
		self.prepare_lock()?;
		LockFile::exclusive(&self.path)
	}

	fn is_linked(&self) -> bool {
		self.path
			.ancestors()
			.skip(1)
			.take(STORE_LEVEL_COUNT)
			.any(Path::is_symlink)
	}

	pub(crate) fn new(version_dir: &Path, area: Area, key: &Key) -> Self {
		let [first_byte, ..] = key.to_byte_array();
		let shard = version_dir
			.join(area.dir_name())
			.join(format!("{first_byte:02x}"));
		Self {
			path: shard.join(key.to_string()),
			shard,
		}
	}

	pub(crate) fn open(&self) -> io::Result<Option<File>> {
		if self.is_linked() {
			Ok(None)
		} else {
			open_regular(&self.path)
		}
	}

	pub(crate) fn path(&self) -> &Path {
		&self.path
	}

	fn prepare_lock(&self) -> io::Result<()> {
		self.create_dir()?;
		self.unlink_special_file()
	}

	pub(crate) fn read_sealed(&self, now: Timestamp) -> io::Result<Option<Vec<u8>>> {
		let Some(file) = self.open()? else {
			return Ok(None);
		};
		read_bounded(&file).map(|found| {
			found.as_deref().and_then(unsealed).map(|content| {
				refresh_if_old(&file, now);
				content.to_vec()
			})
		})
	}

	pub(crate) fn remove(&self) -> io::Result<bool> {
		if self.is_linked() {
			return Ok(false);
		}
		absent_as_none(fs::remove_file(&self.path)).map(|removed| removed.is_some())
	}

	pub(crate) fn replace(&self, byte_list: &[u8]) -> io::Result<()> {
		self.create_dir()?;
		replace(&self.shard, &self.path, byte_list)
	}

	pub(crate) fn replace_sealed(&self, content: &[u8]) -> io::Result<()> {
		if content.len() > CONTENT_LIMIT {
			return Err(ErrorKind::FileTooLarge.into());
		}
		self.replace(&sealed(content))
	}

	pub(crate) fn try_exclusive(&self, flock_call: &dyn FlockCall) -> io::Result<Option<LockFile>> {
		self.prepare_lock()?;
		let taken = LockFile::taken(
			&self.path,
			OpenMode::Create,
			FlockOperation::NonBlockingLockExclusive,
			flock_call,
		);
		match taken {
			Err(error) if error.kind() == ErrorKind::WouldBlock => Ok(None),
			other => other.map(Some),
		}
	}

	fn unlink_special_file(&self) -> io::Result<()> {
		let is_special = fs::symlink_metadata(&self.path)
			.is_ok_and(|metadata| !metadata.is_file() && !metadata.is_dir());
		if is_special {
			absent_as_none(fs::remove_file(&self.path)).map(drop)
		} else {
			Ok(())
		}
	}
}
