use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::{MetadataExt as _, symlink};
use std::time::Duration;

use crate::test_support::{NOW, ScratchStore, sample_key, set_mode};
use crate::{Store, StoreSize, SweepReport};

const LENGTH: u64 = 0x10_0000;

#[test]
fn linked_directory_is_unlinked_and_never_entered() {
	let scratch = ScratchStore::new().unwrap();
	scratch.store.put_value(&sample_key("lint"), b"").unwrap();
	let elsewhere = scratch.dir.path().join("elsewhere");
	fs::create_dir_all(&elsewhere).unwrap();
	fs::write(elsewhere.join("foreign"), "foreign").unwrap();
	let link = scratch.version_dir().join("value").join("zz");
	symlink(&elsewhere, &link).unwrap();
	assert_eq!(scratch.store.size().unwrap().file_count, 2);
	assert_eq!(scratch.store.clear().unwrap().file_count, 2);
	assert!(!link.is_symlink());
	assert!(elsewhere.join("foreign").exists());
}

#[test]
fn linked_version_directory_is_an_empty_store() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	scratch.store.put_value(&key, b"verdict").unwrap();
	let other_root = scratch.dir.path().join("other");
	fs::create_dir_all(&other_root).unwrap();
	let _: SweepReport = scratch.store.sweep(NOW, Duration::MAX).unwrap();
	symlink(scratch.version_dir(), other_root.join("v1")).unwrap();
	let linked = Store::open(&other_root);
	assert!(linked.sweep_due(NOW));
	assert_eq!(linked.size().unwrap(), StoreSize::default());
	assert_eq!(linked.clear().unwrap(), StoreSize::default());
	assert!(scratch.version_dir().join("sweep").exists());
	assert!(!scratch.store.sweep_due(NOW));
	assert!(scratch.store.value(&key, NOW).unwrap().is_some());
}

fn assert_readable_shard_is_emptied(clean: fn(&Store) -> io::Error, mode: u32) {
	let scratch = ScratchStore::new().unwrap();
	let stuck = scratch.foreign("value", &sample_key("stuck"));
	fs::write(&stuck, "").unwrap();
	let readable_list = ["a", "b", "c", "d"].map(|name| {
		let path = scratch.foreign("value", &sample_key(name));
		fs::write(&path, "").unwrap();
		path
	});
	let stuck_shard = stuck.parent().unwrap();
	set_mode(stuck_shard, mode);
	let error = clean(&scratch.store);
	set_mode(stuck_shard, 0o700);
	assert_eq!(error.kind(), ErrorKind::PermissionDenied);
	assert!(stuck.exists());
	assert!(readable_list.iter().all(|path| !path.exists()));
}

fn clear_error(store: &Store) -> io::Error {
	store.clear().unwrap_err()
}

fn sweep_error(store: &Store) -> io::Error {
	store.sweep(NOW, Duration::ZERO).unwrap_err()
}

#[test]
fn directory_that_cannot_be_listed_keeps_no_other_from_being_emptied() {
	for mode in [0o000, 0o400] {
		assert_readable_shard_is_emptied(clear_error, mode);
		assert_readable_shard_is_emptied(sweep_error, mode);
	}
}

#[test]
fn directory_that_cannot_be_listed_is_an_error() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	scratch.store.put_value(&key, b"verdict").unwrap();
	let shard = scratch.entry("value", &key).parent().unwrap().to_path_buf();
	for mode in [0o000, 0o400] {
		set_mode(&shard, mode);
		let error_list = [
			scratch.store.size().unwrap_err(),
			scratch.store.clear().unwrap_err(),
			scratch.store.sweep(NOW, Duration::ZERO).unwrap_err(),
		];
		set_mode(&shard, 0o700);
		assert_eq!(
			error_list.map(|error| error.kind()),
			[ErrorKind::PermissionDenied; 3]
		);
	}
	assert!(scratch.store.value(&key, NOW).unwrap().is_some());
}

#[test]
fn size_counts_the_blocks_of_a_file_and_not_its_length() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("sparse");
	let path = scratch.foreign("value", &key);
	fs::File::create(&path).unwrap().set_len(LENGTH).unwrap();
	let size = scratch.store.size().unwrap();
	assert_eq!(size.file_count, 1);
	assert!(size.byte_count < LENGTH, "{size:?}");
	fs::write(&path, b"1").unwrap();
	assert_eq!(
		scratch.store.size().unwrap().byte_count,
		fs::metadata(&path).unwrap().blocks().saturating_mul(512)
	);
}
