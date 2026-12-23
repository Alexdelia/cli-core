use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};

use super::first_error::FirstError;
use super::stamp::STAMP_NAME;
use super::stored_file::StoredFile;
use crate::place::absent_as_none;

#[derive(Debug, Default)]
pub(super) struct Tree {
	pub dir_list: Vec<PathBuf>,
	pub file_list: Vec<StoredFile>,
	pub first_error: FirstError,
}

impl Tree {
	pub(super) fn read(version_dir: &Path) -> Self {
		let mut tree = Self::default();
		let stamp = version_dir.join(STAMP_NAME);
		let mut pending = Vec::new();
		if is_plain_dir(version_dir) {
			pending.push(version_dir.to_path_buf());
		}
		while let Some(dir) = pending.pop() {
			let listed = tree.first_error.success(entry_list(&dir));
			for entry in listed.into_iter().flatten() {
				let found = tree.first_error.success(absent_as_none(entry.metadata()));
				match found.flatten() {
					Some(metadata) if metadata.is_dir() => pending.push(entry.path()),
					Some(metadata) if entry.path() != stamp => {
						tree.file_list
							.push(StoredFile::listed(entry.path(), &metadata));
					}
					Some(_) | None => {}
				}
			}
			tree.dir_list.push(dir);
		}
		tree
	}

	pub(super) fn remove_empty_dir(&self) {
		for dir in self.dir_list.iter().rev() {
			let _: Option<()> = fs::remove_dir(dir).ok();
		}
	}
}

fn entry_list(dir: &Path) -> io::Result<Vec<DirEntry>> {
	absent_as_none(fs::read_dir(dir).and_then(Iterator::collect)).map(Option::unwrap_or_default)
}

pub(super) fn is_plain_dir(path: &Path) -> bool {
	fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}
