use std::path::{Path, PathBuf};

use lockfile::LockFile;
use tempfile::TempDir;

pub(crate) fn free_slot_count(root: &TempDir, slot_count: u32) -> usize {
	(0..slot_count)
		.filter(|slot| !slot_is_held(root, *slot))
		.count()
}

fn is_held(path: &Path) -> bool {
	LockFile::try_exclusive(path).unwrap().is_none()
}

pub(crate) fn slot_is_held(root: &TempDir, slot: u32) -> bool {
	is_held(&slot_path(root, slot))
}

pub(crate) fn slot_path(root: &TempDir, slot: u32) -> PathBuf {
	root.path().join("budget").join(format!("slot-{slot}.lock"))
}

pub(crate) fn turn_is_held(root: &TempDir) -> bool {
	is_held(&turn_path(root))
}

pub(crate) fn turn_path(root: &TempDir) -> PathBuf {
	root.path().join("budget").join("turn.lock")
}
