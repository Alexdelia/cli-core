use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::thread;
use std::time::Duration;

use crate::place::sealed;
use crate::test_support::{
	NOW, ScratchStore, inode, mode, modified, sample_key, set_age, set_mode,
};

const LIMIT: usize = 3;

fn pushed(scratch: &ScratchStore, entry_list: &[&str], limit: usize) -> Vec<String> {
	let work = sample_key("lint");
	for entry in entry_list {
		scratch
			.store
			.push_record(&work, entry.as_bytes(), limit, NOW)
			.unwrap();
	}
	text_list(scratch)
}

fn text_list(scratch: &ScratchStore) -> Vec<String> {
	scratch
		.store
		.record_list(&sample_key("lint"))
		.unwrap()
		.into_iter()
		.map(|entry| String::from_utf8(entry).unwrap())
		.collect()
}

#[test]
fn record_list_is_newest_first_and_drops_the_oldest_past_the_limit() {
	let scratch = ScratchStore::new().unwrap();
	assert_eq!(text_list(&scratch), [""; 0]);
	assert!(!scratch.store.root().exists());
	assert_eq!(pushed(&scratch, &["a", "b"], LIMIT), ["b", "a"]);
	assert_eq!(pushed(&scratch, &["c", ""], LIMIT), ["", "c", "b"]);
	assert_eq!(mode(&scratch.entry("record", &sample_key("lint"))), 0o600);
}

#[test]
fn pushing_the_newest_again_only_refreshes_it() {
	let scratch = ScratchStore::new().unwrap();
	assert_eq!(pushed(&scratch, &["a", "b"], LIMIT), ["b", "a"]);
	let path = scratch.entry("record", &sample_key("lint"));
	let before = fs::read(&path).unwrap();
	let stored_inode = inode(&path);
	set_age(&path, NOW, Duration::from_mins(1));
	assert_eq!(pushed(&scratch, &["b"], LIMIT), ["b", "a"]);
	assert_eq!(modified(&path), NOW);
	assert_eq!(inode(&path), stored_inode);
	assert_eq!(fs::read(&path).unwrap(), before);
	assert_eq!(pushed(&scratch, &["a"], LIMIT), ["a", "b", "a"]);
}

#[test]
fn lower_limit_applies_to_what_is_already_stored() {
	let scratch = ScratchStore::new().unwrap();
	assert_eq!(pushed(&scratch, &["a", "b", "c"], LIMIT), ["c", "b", "a"]);
	assert_eq!(pushed(&scratch, &["c"], 1), ["c"]);
	assert_eq!(pushed(&scratch, &["d"], 0), [""; 0]);
}

#[test]
fn reading_refreshes_a_record_older_than_a_day() {
	let scratch = ScratchStore::new().unwrap();
	assert_eq!(pushed(&scratch, &["a"], LIMIT), ["a"]);
	let path = scratch.entry("record", &sample_key("lint"));
	set_age(&path, NOW, Duration::from_hours(25));
	assert_eq!(text_list(&scratch), ["a"]);
	assert_eq!(modified(&path), NOW);
}

#[test]
fn corrupt_record_reads_as_absent_and_is_replaced() {
	let scratch = ScratchStore::new().unwrap();
	let path = scratch.foreign("record", &sample_key("lint"));
	for content in [Vec::new(), b"garbage".to_vec(), sealed(b"malformed")] {
		fs::write(&path, content).unwrap();
		assert_eq!(text_list(&scratch), [""; 0]);
		assert_eq!(pushed(&scratch, &["a"], LIMIT), ["a"]);
	}
}

#[test]
fn unreadable_record_is_an_error() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	assert_eq!(pushed(&scratch, &["a"], LIMIT), ["a"]);
	set_mode(&scratch.entry("record", &work), 0o000);
	let unread = scratch.store.record_list(&work).unwrap_err();
	assert_eq!(unread.kind(), ErrorKind::PermissionDenied);
	let unwritten = scratch.store.push_record(&work, b"b", LIMIT, NOW);
	assert_eq!(unwritten.unwrap_err().kind(), ErrorKind::PermissionDenied);
}

#[test]
fn concurrent_writers_lose_no_entry() {
	const WRITER_COUNT: usize = 8;
	const ROUND_COUNT: usize = 10;
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	thread::scope(|scope| {
		for writer in 0..WRITER_COUNT {
			let store = ScratchStore::reopened(scratch.store.root());
			drop(scope.spawn(move || {
				for round in 0..ROUND_COUNT {
					let entry = format!("{writer}-{round}");
					store
						.push_record(&work, entry.as_bytes(), usize::MAX, NOW)
						.unwrap();
				}
			}));
		}
	});
	let entry_set: BTreeSet<String> = text_list(&scratch).into_iter().collect();
	assert_eq!(entry_set.len(), WRITER_COUNT * ROUND_COUNT);
}
