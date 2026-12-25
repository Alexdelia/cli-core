use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;

use lockfile::SystemFlock;

use super::{Area, Place};
use crate::test_support::sample_key;

#[test]
fn place_is_sharded_by_the_first_two_digits_of_its_key() {
	let dir = tempfile::tempdir().unwrap();
	let key = sample_key("lint");
	let text = key.to_string();
	for (area, name) in [
		(Area::Flight, "flight"),
		(Area::Ledger, "ledger"),
		(Area::Record, "record"),
		(Area::Value, "value"),
	] {
		let expected = dir
			.path()
			.join(name)
			.join(text.get(..2).unwrap())
			.join(&text);
		assert_eq!(Place::new(dir.path(), area, &key).path(), expected);
	}
}

#[test]
fn locking_replaces_a_link_and_keeps_its_target() {
	let dir = tempfile::tempdir().unwrap();
	let target = dir.path().join("target");
	fs::write(&target, "foreign").unwrap();
	let place = Place::new(&dir.path().join("v1"), Area::Ledger, &sample_key("lint"));
	fs::create_dir_all(place.path().parent().unwrap()).unwrap();
	symlink(&target, place.path()).unwrap();
	drop(place.exclusive().unwrap());
	assert!(!place.path().is_symlink());
	assert_eq!(fs::read_to_string(&target).unwrap(), "foreign");
}

#[test]
fn nothing_is_locked_through_a_linked_directory() {
	let dir = tempfile::tempdir().unwrap();
	let elsewhere = dir.path().join("elsewhere");
	fs::create_dir_all(&elsewhere).unwrap();
	let version_dir = dir.path().join("v1");
	symlink(&elsewhere, &version_dir).unwrap();
	let place = Place::new(&version_dir, Area::Ledger, &sample_key("lint"));
	let waiting = place.exclusive().unwrap_err();
	assert_eq!(waiting.kind(), ErrorKind::NotADirectory);
	let trying = place.try_exclusive(&SystemFlock).unwrap_err();
	assert_eq!(trying.kind(), ErrorKind::NotADirectory);
	assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
}

#[test]
fn second_exclusive_attempt_is_refused_while_the_first_holds() {
	let dir = tempfile::tempdir().unwrap();
	let place = Place::new(dir.path(), Area::Flight, &sample_key("lint"));
	let held = place.try_exclusive(&SystemFlock).unwrap().unwrap();
	assert!(place.try_exclusive(&SystemFlock).unwrap().is_none());
	drop(held);
	assert!(place.try_exclusive(&SystemFlock).unwrap().is_some());
}
