use std::fs;
use std::path::Path;
use std::time::SystemTime;

use jiff::Timestamp;
use lockfile::LockFile;

use super::pass::remove_expired;
use super::stored_file::StoredFile;
use super::tree::Tree;
use crate::test_support::{NOW, ScratchStore, sample_key, set_age};
use crate::{Key, Store, SweepReport};

fn age_to_the_epoch(path: &Path) {
	set_age(
		path,
		NOW,
		NOW.duration_since(Timestamp::UNIX_EPOCH).unsigned_abs(),
	);
}

fn is_from_the_epoch(file: &StoredFile) -> bool {
	file.modified <= SystemTime::UNIX_EPOCH
}

fn swept_after(scratch: &ScratchStore, use_store: impl Fn(&Store)) -> SweepReport {
	let tree = Tree::read(&scratch.version_dir());
	assert!(tree.file_list.iter().all(is_from_the_epoch));
	use_store(&scratch.store);
	remove_expired(tree, &is_from_the_epoch).unwrap()
}

fn aged_store(work: &Key) -> ScratchStore {
	let scratch = ScratchStore::new().unwrap();
	let store = &scratch.store;
	store.put_value(work, b"verdict").unwrap();
	store.push_record(work, b"verdict", 3, NOW).unwrap();
	store.ledger(work).unwrap().add(&[*work]).unwrap();
	for area in ["value", "record", "ledger"] {
		age_to_the_epoch(&scratch.entry(area, work));
	}
	scratch
}

#[test]
fn file_used_after_the_listing_is_kept() {
	let work = sample_key("lint");
	let good = sample_key("good");
	let scratch = aged_store(&work);
	let report = swept_after(&scratch, |store| {
		assert!(store.value(&work, NOW).unwrap().is_some());
		store.push_record(&work, b"newer", 3, NOW).unwrap();
		store.ledger(&work).unwrap().add(&[good]).unwrap();
	});
	assert_eq!((report.removed.file_count, report.kept.file_count), (0, 3));
	let store = &scratch.store;
	assert!(store.value(&work, NOW).unwrap().is_some());
	assert_eq!(store.record_list(&work).unwrap().len(), 2);
	assert_eq!(store.ledger(&work).unwrap().len(), 2);
}

#[test]
fn file_only_read_after_the_listing_is_kept() {
	let work = sample_key("lint");
	let scratch = aged_store(&work);
	let report = swept_after(&scratch, |store| {
		assert_eq!(store.record_list(&work).unwrap().len(), 1);
		assert_eq!(store.ledger(&work).unwrap().len(), 1);
	});
	assert_eq!((report.removed.file_count, report.kept.file_count), (1, 2));
	assert!(scratch.entry("record", &work).exists());
	assert!(scratch.entry("ledger", &work).exists());
	assert!(!scratch.entry("value", &work).exists());
}

#[test]
fn file_gone_after_the_listing_is_neither_removed_nor_kept() {
	let work = sample_key("lint");
	let scratch = aged_store(&work);
	let report = swept_after(&scratch, |store| {
		assert_eq!(store.clear().unwrap().file_count, 3);
	});
	assert_eq!(report, SweepReport::default());
	assert_eq!(fs::read_dir(scratch.store.root()).unwrap().count(), 0);
}

#[test]
fn file_removed_by_the_process_that_held_it_is_neither_removed_nor_kept() {
	let work = sample_key("lint");
	let scratch = aged_store(&work);
	let held = scratch.entry("record", &work);
	let lock = LockFile::exclusive(&held).unwrap();
	let mut tree = Tree::read(&scratch.version_dir());
	tree.file_list.sort_by_key(|file| file.path != held);
	let report = remove_expired(tree, &|file| {
		if file.path != held && held.exists() {
			fs::remove_file(&held).unwrap();
		}
		true
	})
	.unwrap();
	assert_eq!((report.removed.file_count, report.kept.file_count), (2, 0));
	drop(lock);
}
