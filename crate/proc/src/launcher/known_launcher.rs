use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

#[derive(Debug)]
pub(super) struct KnownLauncher {
	usable_map: Mutex<BTreeMap<PathBuf, bool>>,
}

impl KnownLauncher {
	pub(super) fn is_usable(
		&self,
		executable: &Path,
		ask: impl FnOnce() -> io::Result<bool>,
	) -> io::Result<bool> {
		let mut usable_map = self
			.usable_map
			.lock()
			.unwrap_or_else(PoisonError::into_inner);
		usable_map.get(executable).copied().map_or_else(
			|| {
				ask().inspect(|usable| {
					let _: Option<bool> = usable_map.insert(executable.to_path_buf(), *usable);
				})
			},
			Ok,
		)
	}

	pub(super) const fn new() -> Self {
		Self {
			usable_map: Mutex::new(BTreeMap::new()),
		}
	}
}
