use std::io;
use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;

use super::stamp::{remove, stamp};
use super::stored_file::{Fate, StoredFile};
use super::tree::Tree;
use super::{StoreSize, SweepReport};
use crate::place::age_cutoff;

const TEMPORARY_AGE: Duration = Duration::from_hours(1);

pub(crate) fn clear(version_dir: &Path) -> io::Result<StoreSize> {
	remove(version_dir);
	remove_expired(Tree::read(version_dir), &|_| true).map(|report| report.removed)
}

pub(super) fn remove_expired(
	mut tree: Tree,
	is_expired: &dyn Fn(&StoredFile) -> bool,
) -> io::Result<SweepReport> {
	let mut report = SweepReport::default();
	let mut held_list = Vec::new();
	for file in &tree.file_list {
		match tree.first_error.success(file.remove_if(is_expired)) {
			Some(Fate::Gone) => {}
			Some(Fate::Held) => held_list.push(file),
			Some(Fate::Removed) => report.removed.add_file(file.byte_count),
			Some(Fate::Kept) | None => report.kept.add_file(file.byte_count),
		}
	}
	for file in held_list.into_iter().filter(|file| file.is_present()) {
		report.kept.add_file(file.byte_count);
	}
	tree.remove_empty_dir();
	tree.first_error.into_result().map(|()| report)
}

pub(crate) fn size(version_dir: &Path) -> io::Result<StoreSize> {
	let tree = Tree::read(version_dir);
	let mut size = StoreSize::default();
	for file in &tree.file_list {
		size.add_file(file.byte_count);
	}
	tree.first_error.into_result().map(|()| size)
}

pub(crate) fn sweep(
	version_dir: &Path,
	now: Timestamp,
	retention: Duration,
) -> io::Result<SweepReport> {
	let kept_after = age_cutoff(now, retention);
	let temporary_kept_after = age_cutoff(now, TEMPORARY_AGE);
	let dated = stamp(version_dir, now);
	let report = remove_expired(Tree::read(version_dir), &|file| {
		let cutoff = if file.is_temporary {
			temporary_kept_after
		} else {
			kept_after
		};
		file.modified < cutoff
	});
	dated.or_else(|_| stamp(version_dir, now)).and(report)
}
