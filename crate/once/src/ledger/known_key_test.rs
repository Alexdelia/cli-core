use std::fs;
use std::io::ErrorKind;
use std::thread;
use std::time::Duration;

use super::capacity::Capacity;
use crate::Key;
use crate::test_support::{NOW, ScratchStore, mode, modified, sample_key, set_age, set_mode};

const DAY: Duration = Duration::from_hours(24);

fn key_list(name: &str, count: usize) -> Vec<Key> {
	(0..count)
		.map(|index| sample_key(&format!("{name}-{index}")))
		.collect()
}

#[test]
fn added_key_is_known_to_this_value_and_to_the_next_load() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let good_list = key_list("good", 3);
	let mut ledger = scratch.store.ledger(&work).unwrap();
	assert!(ledger.is_empty());
	ledger.add(&good_list[..2]).unwrap();
	ledger.add(&good_list[1..]).unwrap();
	for loaded in [ledger, scratch.store.ledger(&work).unwrap()] {
		assert!(!loaded.is_empty());
		assert_eq!(loaded.len(), 3);
		assert!(good_list.iter().all(|key| loaded.contains(key)));
		assert!(!loaded.contains(&sample_key("bad")));
	}
	assert!(
		scratch
			.store
			.ledger(&sample_key("other"))
			.unwrap()
			.is_empty()
	);
}

#[test]
fn file_holds_one_sixteen_byte_record_per_new_key_then_its_capacity() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let good_list = key_list("good", 2);
	let mut ledger = scratch.store.ledger(&work).unwrap();
	ledger
		.add(&[good_list[0], good_list[1], good_list[0]])
		.unwrap();
	let path = scratch.entry("ledger", &work);
	let expected: Vec<u8> = good_list
		.iter()
		.chain(&[Capacity::since(NOW).to_mark()])
		.flat_map(|key| key.to_byte_array())
		.collect();
	assert_eq!(fs::read(&path).unwrap(), expected);
	assert_eq!(mode(&path), 0o600);
}

#[test]
fn nothing_new_does_no_io() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let good_list = key_list("good", 2);
	let mut ledger = scratch.store.ledger(&work).unwrap();
	ledger.add(&[]).unwrap();
	assert!(!scratch.store.root().exists());
	ledger.add(&good_list).unwrap();
	fs::remove_dir_all(scratch.store.root()).unwrap();
	ledger.add(&good_list).unwrap();
	assert!(!scratch.store.root().exists());
}

#[test]
fn failed_add_leaves_the_key_unknown() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let good_list = key_list("good", 2);
	let mut ledger = scratch.store.ledger(&work).unwrap();
	ledger.add(&good_list[..1]).unwrap();
	let path = scratch.entry("ledger", &work);
	set_mode(&path, 0o400);
	let error = ledger.add(&good_list).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::PermissionDenied);
	assert_eq!(ledger.len(), 1);
	assert!(!ledger.contains(&good_list[1]));
	set_mode(&path, 0o600);
	ledger.add(&good_list).unwrap();
	assert_eq!(scratch.store.ledger(&work).unwrap().len(), 2);
}

#[test]
fn unreadable_ledger_is_an_error() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let path = scratch.foreign("ledger", &work);
	fs::write(&path, "").unwrap();
	set_mode(&path, 0o000);
	let error = scratch.store.ledger(&work).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

#[test]
fn loading_refreshes_only_a_ledger_older_than_a_day() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let mut ledger = scratch.store.ledger(&work).unwrap();
	ledger.add(&key_list("good", 1)).unwrap();
	let path = scratch.entry("ledger", &work);
	for (age, expected) in [(DAY, NOW - DAY), (DAY + Duration::from_secs(1), NOW)] {
		set_age(&path, NOW, age);
		assert_eq!(scratch.store.ledger(&work).unwrap().len(), 1);
		assert_eq!(modified(&path), expected);
	}
}

#[test]
fn concurrent_writers_lose_no_key() {
	const WRITER_COUNT: usize = 8;
	const ROUND_COUNT: usize = 20;
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	thread::scope(|scope| {
		for writer in 0..WRITER_COUNT {
			let store = ScratchStore::reopened(scratch.store.root());
			drop(scope.spawn(move || {
				let mut ledger = store.ledger(&work).unwrap();
				for key in key_list(&format!("writer-{writer}"), ROUND_COUNT) {
					ledger.add(&[key]).unwrap();
				}
			}));
		}
	});
	let ledger = scratch.store.ledger(&work).unwrap();
	assert_eq!(ledger.len(), WRITER_COUNT * ROUND_COUNT);
	for writer in 0..WRITER_COUNT {
		let written = key_list(&format!("writer-{writer}"), ROUND_COUNT);
		assert!(written.iter().all(|key| ledger.contains(key)));
	}
}
