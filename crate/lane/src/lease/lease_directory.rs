use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Component, Path, PathBuf};

use clock::Clock;
use futures::future::LocalBoxFuture;
use lockfile::LockFile;

use super::acquire;
use super::lease_error::Failure;
use super::lease_file::{FileLease, SharedLease};
use super::lease_holder::Holder;

const PRIVATE_DIR_MODE: u32 = 0o700;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Directory {
	root: PathBuf,
}

impl Directory {
	pub fn acquire<'acquire>(
		&'acquire self,
		key: &'acquire str,
		holder: &'acquire Holder,
		clock: &'acquire dyn Clock,
		cancelled: &'acquire dyn Fn() -> bool,
	) -> LocalBoxFuture<'acquire, Result<FileLease, Failure>> {
		acquire::acquire(self, key, holder, clock, cancelled)
	}

	pub fn holder(&self, key: &str) -> Result<Option<Holder>, Failure> {
		let path = self.path(key)?;
		if !LockFile::is_held(&path).map_err(Failure::io_at(&path))? {
			return Ok(None);
		}
		let text = fs::read_to_string(&path).map_err(Failure::io_at(&path))?;
		if text.is_empty() {
			return Ok(None);
		}
		Holder::decode(&text)
			.map(Some)
			.ok_or(Failure::CorruptHolder { path })
	}

	pub fn is_held(&self, key: &str) -> Result<bool, Failure> {
		let path = self.path(key)?;
		LockFile::is_held(&path).map_err(Failure::io_at(&path))
	}

	#[must_use]
	pub fn new<Root>(root: Root) -> Self
	where
		Root: Into<PathBuf>,
	{
		Self { root: root.into() }
	}

	pub fn path(&self, key: &str) -> Result<PathBuf, Failure> {
		join_key(&self.root, key)
	}

	pub fn remove_if_free(&self, key: &str) -> Result<bool, Failure> {
		let path = self.path(key)?;
		LockFile::remove_if_free(&path).map_err(Failure::io_at(&path))
	}

	#[must_use]
	pub fn root(&self) -> &Path {
		&self.root
	}

	pub fn shared(&self, key: &str) -> Result<SharedLease, Failure> {
		acquire::shared(self, key)
	}

	pub fn try_acquire(&self, key: &str, holder: &Holder) -> Result<FileLease, Failure> {
		acquire::try_acquire(self, key, holder)
	}

	pub fn try_shared(&self, key: &str) -> Result<Option<SharedLease>, Failure> {
		acquire::try_shared(self, key)
	}
}

pub(crate) fn ensure_private_dir(path: &Path) -> Result<(), Failure> {
	DirBuilder::new()
		.recursive(true)
		.mode(PRIVATE_DIR_MODE)
		.create(path)
		.map_err(Failure::io_at(path))
}

pub(crate) fn join_key(root: &Path, key: &str) -> Result<PathBuf, Failure> {
	let path = Path::new(key);
	let valid = !key.is_empty()
		&& !path.is_absolute()
		&& path
			.components()
			.all(|component| matches!(component, Component::Normal(_)));
	if !valid {
		return Err(Failure::InvalidKey {
			key: key.to_owned(),
		});
	}
	Ok(root.join(path))
}
