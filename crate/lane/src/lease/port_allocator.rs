use std::fmt;
use std::path::{Path, PathBuf};

use lockfile::LockFile;

use super::lease_directory::{ensure_private_dir, join_key};
use super::lease_error::Failure;
use super::port_guard::PortGuard;
use super::port_probe::PortProbe;
use super::port_range::PortRange;

pub struct PortAllocator<'probe> {
	path_key: String,
	probe: &'probe dyn PortProbe,
	range: PortRange,
	root: PathBuf,
	start: u64,
}

impl<'probe> PortAllocator<'probe> {
	fn candidate_list(&self) -> impl Iterator<Item = u16> + '_ {
		let start = self.range.start;
		let end = self.range.end;
		let offset = self
			.start
			.checked_rem(u64::from(self.range.len()))
			.unwrap_or(0);
		(start..=end)
			.filter(move |port| u64::from(port.saturating_sub(start)) >= offset)
			.chain((start..=end).filter(move |port| u64::from(port.saturating_sub(start)) < offset))
	}

	pub fn join(&self, port: u16) -> Result<PortGuard, Failure> {
		let _pool_lock = self.lock_pool()?;
		let path = self.port_lock_path(port)?;
		let exclusive = LockFile::try_exclusive(&path).map_err(Failure::io_at(&path))?;
		if exclusive.is_some() {
			return Err(Failure::NotLeased { port });
		}
		let lock = LockFile::shared(&path).map_err(Failure::io_at(&path))?;
		Ok(PortGuard::new(port, lock))
	}

	pub fn lease(&self, count: usize) -> Result<Vec<PortGuard>, Failure> {
		self.validate_range()?;
		let _pool_lock = self.lock_pool()?;
		let mut guard_list = Vec::with_capacity(count);
		for port in self.candidate_list() {
			if guard_list.len() == count {
				break;
			}
			if let Some(guard) = self.take_port(port, true)? {
				guard_list.push(guard);
			}
		}
		if guard_list.len() < count {
			return Err(Failure::PoolExhausted { range: self.range });
		}
		Ok(guard_list)
	}

	pub fn lease_exact(&self, port_list: &[u16]) -> Result<Option<Vec<PortGuard>>, Failure> {
		self.validate_range()?;
		let _pool_lock = self.lock_pool()?;
		self.take_exact(port_list, true)
	}

	pub fn lease_exact_unprobed(
		&self,
		port_list: &[u16],
	) -> Result<Option<Vec<PortGuard>>, Failure> {
		self.validate_range()?;
		let _pool_lock = self.lock_pool()?;
		self.take_exact(port_list, false)
	}

	fn lock_pool(&self) -> Result<LockFile, Failure> {
		let port_dir = self.port_dir_path()?;
		ensure_private_dir(&port_dir)?;
		let path = self.root.join("pool.lock");
		LockFile::exclusive(&path).map_err(Failure::io_at(&path))
	}

	#[must_use]
	pub fn new(
		root: &Path,
		path_key: &str,
		range: PortRange,
		probe: &'probe dyn PortProbe,
		start: u64,
	) -> Self {
		Self {
			path_key: path_key.to_owned(),
			probe,
			range,
			root: root.to_path_buf(),
			start,
		}
	}

	fn port_dir_path(&self) -> Result<PathBuf, Failure> {
		join_key(&self.root, &self.path_key)
	}

	fn port_lock_path(&self, port: u16) -> Result<PathBuf, Failure> {
		Ok(self.port_dir_path()?.join(format!("{port}.lock")))
	}

	fn take_exact(
		&self,
		port_list: &[u16],
		probed: bool,
	) -> Result<Option<Vec<PortGuard>>, Failure> {
		let mut guard_list = Vec::with_capacity(port_list.len());
		for port in port_list {
			let Some(guard) = self.take_port(*port, probed)? else {
				return Ok(None);
			};
			guard_list.push(guard);
		}
		Ok(Some(guard_list))
	}

	fn take_port(&self, port: u16, probed: bool) -> Result<Option<PortGuard>, Failure> {
		let path = self.port_lock_path(port)?;
		let Some(exclusive) = LockFile::try_exclusive(&path).map_err(Failure::io_at(&path))? else {
			return Ok(None);
		};
		if probed && !self.probe.is_free(port) {
			return Ok(None);
		}
		drop(exclusive);
		let lock = LockFile::shared(&path).map_err(Failure::io_at(&path))?;
		Ok(Some(PortGuard::new(port, lock)))
	}

	const fn validate_range(&self) -> Result<(), Failure> {
		if self.range.start <= self.range.end {
			Ok(())
		} else {
			Err(Failure::InvalidRange { range: self.range })
		}
	}
}

impl fmt::Debug for PortAllocator<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("PortAllocator")
			.field("path_key", &self.path_key)
			.field("range", &self.range)
			.field("root", &self.root)
			.field("start", &self.start)
			.finish_non_exhaustive()
	}
}
