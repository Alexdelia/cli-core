use std::fs;

use tempfile::TempDir;

use super::stale_reclaim::reclaim_stale;
use super::{Directory, Holder};

fn directory() -> (TempDir, Directory) {
	let sandbox = TempDir::new().unwrap();
	let directory = Directory::new(sandbox.path());
	(sandbox, directory)
}

#[test]
fn dead_holder_record_is_reclaimed() {
	let (_sandbox, directory) = directory();
	let path = directory.path("work.lock").unwrap();
	let dead_holder = Holder::new(u32::MAX, "dead run");
	fs::write(&path, dead_holder.encode()).unwrap();
	assert!(reclaim_stale(&path).unwrap());
	assert!(!path.exists());
	let live_holder = Holder::current("live run");
	let lease = directory.try_acquire("work.lock", &live_holder).unwrap();
	assert_eq!(lease.holder(), &live_holder);
}

#[test]
fn live_holder_record_is_kept_when_lock_is_free() {
	let (_sandbox, directory) = directory();
	let live_holder = Holder::current("live run");
	let lease = directory.try_acquire("work.lock", &live_holder).unwrap();
	drop(lease);
	let path = directory.path("work.lock").unwrap();
	assert!(!reclaim_stale(&path).unwrap());
	assert!(path.exists());
	let next_holder = Holder::current("next run");
	let next = directory.try_acquire("work.lock", &next_holder).unwrap();
	assert_eq!(next.holder(), &next_holder);
}

#[test]
fn corrupt_and_missing_records_are_reclaimed() {
	let (_sandbox, directory) = directory();
	let path = directory.path("work.lock").unwrap();
	assert!(!reclaim_stale(&path).unwrap());
	fs::write(&path, "not a holder").unwrap();
	assert!(reclaim_stale(&path).unwrap());
	assert!(!path.exists());
}
