use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::time::Duration;

use jiff::Timestamp;

use crate::test_support::{NOW, ScratchStore, mode, modified, sample_key, set_age, set_mode};

const DAY: Duration = Duration::from_hours(24);
const SECOND: Duration = Duration::from_secs(1);

#[test]
fn value_round_trips_and_is_replaced() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	assert_eq!(scratch.store.value(&key, NOW).unwrap(), None);
	for content in [b"verdict".as_slice(), b"", b"replaced"] {
		scratch.store.put_value(&key, content).unwrap();
		assert_eq!(
			scratch.store.value(&key, NOW).unwrap().as_deref(),
			Some(content)
		);
	}
	assert_eq!(
		scratch.store.value(&sample_key("other"), NOW).unwrap(),
		None
	);
}

#[test]
fn value_is_private_and_leaves_no_temporary_file() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	scratch.store.put_value(&key, b"verdict").unwrap();
	let path = scratch.entry("value", &key);
	assert_eq!(mode(&path), 0o600);
	for dir in path.ancestors().skip(1).take(4) {
		assert_eq!(mode(dir), 0o700, "{dir}", dir = dir.display());
	}
	assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn value_with_any_byte_changed_or_cut_is_absent() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	scratch.store.put_value(&key, b"ok").unwrap();
	let path = scratch.entry("value", &key);
	let intact = fs::read(&path).unwrap();
	for index in 0..intact.len() {
		fs::write(&path, &intact[..index]).unwrap();
		assert_eq!(scratch.store.value(&key, NOW).unwrap(), None, "cut {index}");
		let mut changed = intact.clone();
		changed[index] ^= 1;
		fs::write(&path, changed).unwrap();
		assert_eq!(scratch.store.value(&key, NOW).unwrap(), None, "{index}");
	}
	scratch.store.put_value(&key, b"ok").unwrap();
	assert_eq!(fs::read(&path).unwrap(), intact);
}

fn read_after(age: Duration) -> Timestamp {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	scratch.store.put_value(&key, b"verdict").unwrap();
	let path = scratch.entry("value", &key);
	set_age(&path, NOW, age);
	assert!(scratch.store.value(&key, NOW).unwrap().is_some());
	modified(&path)
}

#[test]
fn reading_refreshes_only_a_value_older_than_a_day() {
	assert_eq!(read_after(DAY + SECOND), NOW);
	assert_eq!(read_after(DAY), NOW - DAY);
	assert_eq!(read_after(SECOND), NOW - SECOND);
}

#[test]
fn removing_tells_whether_a_value_was_there() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	assert!(!scratch.store.remove_value(&key).unwrap());
	scratch.store.put_value(&key, b"verdict").unwrap();
	assert!(scratch.store.remove_value(&key).unwrap());
	assert!(!scratch.store.remove_value(&key).unwrap());
	assert_eq!(scratch.store.value(&key, NOW).unwrap(), None);
}

#[test]
fn linked_value_is_never_followed() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	scratch.store.put_value(&key, b"verdict").unwrap();
	let path = scratch.entry("value", &key);
	let elsewhere = scratch.dir.path().join("elsewhere");
	fs::rename(&path, &elsewhere).unwrap();
	symlink(&elsewhere, &path).unwrap();
	assert_eq!(scratch.store.value(&key, NOW).unwrap(), None);
	scratch.store.put_value(&key, b"own").unwrap();
	assert!(!path.is_symlink());
	assert!(fs::read(&elsewhere).unwrap().ends_with(b"verdict"));
}

#[test]
fn linked_directory_is_never_followed() {
	for level in 1..=3 {
		let scratch = ScratchStore::new().unwrap();
		let key = sample_key("lint");
		scratch.store.put_value(&key, b"verdict").unwrap();
		let path = scratch.entry("value", &key);
		let dir = path.ancestors().nth(level).unwrap();
		let elsewhere = scratch.dir.path().join("elsewhere");
		fs::rename(dir, &elsewhere).unwrap();
		symlink(&elsewhere, dir).unwrap();
		assert_eq!(scratch.store.value(&key, NOW).unwrap(), None);
		assert!(!scratch.store.remove_value(&key).unwrap());
		let error = scratch.store.put_value(&key, b"own").unwrap_err();
		assert_eq!(error.kind(), ErrorKind::NotADirectory);
		assert!(fs::read(&path).unwrap().ends_with(b"verdict"));
	}
}

#[test]
fn real_error_is_returned() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	scratch.store.put_value(&key, b"verdict").unwrap();
	let path = scratch.entry("value", &key);
	set_mode(&path, 0o000);
	let unreadable = scratch.store.value(&key, NOW).unwrap_err();
	assert_eq!(unreadable.kind(), ErrorKind::PermissionDenied);
	let shard = path.parent().unwrap();
	set_mode(shard, 0o500);
	let not_written = scratch.store.put_value(&key, b"own").unwrap_err();
	let not_removed = scratch.store.remove_value(&key).unwrap_err();
	set_mode(shard, 0o700);
	assert_eq!(not_written.kind(), ErrorKind::PermissionDenied);
	assert_eq!(not_removed.kind(), ErrorKind::PermissionDenied);
}

#[test]
fn value_that_is_a_directory_reads_as_absent() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	fs::create_dir_all(scratch.foreign("value", &key)).unwrap();
	assert_eq!(scratch.store.value(&key, NOW).unwrap(), None);
	drop(scratch.store.put_value(&key, b"own").unwrap_err());
}
