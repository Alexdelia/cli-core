use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clock::ManualClock;
use tempfile::TempDir;

use super::NOW;
use crate::{Key, Store};

#[derive(Debug)]
pub(crate) struct ScratchStore {
	pub dir: TempDir,
	pub store: Store,
}

impl ScratchStore {
	pub(crate) fn entry(&self, area: &str, key: &Key) -> PathBuf {
		let text = key.to_string();
		self.version_dir()
			.join(area)
			.join(text.get(..2).unwrap())
			.join(text)
	}

	pub(crate) fn foreign(&self, area: &str, key: &Key) -> PathBuf {
		let path = self.entry(area, key);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		path
	}

	pub(crate) fn new() -> io::Result<Self> {
		TempDir::new().map(|dir| {
			let store = Self::reopened(&dir.path().join("once"));
			Self { dir, store }
		})
	}

	pub(crate) fn reopened(root: &Path) -> Store {
		Store::open_with_clock(root, Arc::new(ManualClock::at(NOW)))
	}

	pub(crate) fn version_dir(&self) -> PathBuf {
		self.store.root().join("v1")
	}
}
