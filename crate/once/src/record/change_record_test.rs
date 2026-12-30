use std::fs;
use std::io::ErrorKind;
use std::thread;
use std::time::Duration;

use crate::test_support::{NOW, ScratchStore, inode, modified, sample_key, set_age, set_mode};

const TOO_LARGE: usize = 0x1000_0000;

fn text(entry: Option<&[u8]>) -> String {
	entry.map_or_else(
		|| "none".to_owned(),
		|byte_list| String::from_utf8(byte_list.to_vec()).unwrap(),
	)
}

fn change(scratch: &ScratchStore, change: &dyn Fn(Option<&[u8]>) -> Vec<u8>) {
	let work = sample_key("lint");
	scratch.store.change_record(&work, change, NOW).unwrap();
}

fn record_list(scratch: &ScratchStore) -> Vec<String> {
	let entry_list = scratch.store.record_list(&sample_key("lint")).unwrap();
	entry_list.iter().map(|entry| text(Some(entry))).collect()
}

fn with_mark(entry: Option<&[u8]>) -> Vec<u8> {
	format!("{seen}+", seen = text(entry)).into_bytes()
}

#[test]
fn change_sees_the_newest_entry_and_takes_its_place() {
	let scratch = ScratchStore::new().unwrap();
	change(&scratch, &with_mark);
	assert_eq!(record_list(&scratch), ["none+"]);
	change(&scratch, &with_mark);
	assert_eq!(record_list(&scratch), ["none++"]);
	let work = sample_key("lint");
	scratch.store.push_record(&work, b"new", 3, NOW).unwrap();
	change(&scratch, &with_mark);
	assert_eq!(record_list(&scratch), ["new+", "none++"]);
}

#[test]
fn unchanged_entry_is_only_refreshed() {
	let scratch = ScratchStore::new().unwrap();
	change(&scratch, &with_mark);
	let path = scratch.entry("record", &sample_key("lint"));
	let stored = inode(&path);
	set_age(&path, NOW, Duration::from_mins(1));
	change(&scratch, &|entry| text(entry).into_bytes());
	assert_eq!(inode(&path), stored);
	assert_eq!(modified(&path), NOW);
}

#[test]
fn broken_record_is_seen_as_absent_and_replaced() {
	let scratch = ScratchStore::new().unwrap();
	let path = scratch.foreign("record", &sample_key("lint"));
	fs::write(&path, b"garbage").unwrap();
	change(&scratch, &with_mark);
	assert_eq!(record_list(&scratch), ["none+"]);
}

#[test]
fn refused_change_leaves_the_record_as_it_was() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	change(&scratch, &with_mark);
	let large = |_: Option<&[u8]>| vec![0; TOO_LARGE];
	let error = scratch.store.change_record(&work, &large, NOW).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::FileTooLarge);
	assert_eq!(record_list(&scratch), ["none+"]);
	let path = scratch.entry("record", &work);
	set_mode(&path, 0o000);
	let unread = scratch.store.change_record(&work, &with_mark, NOW);
	assert_eq!(unread.unwrap_err().kind(), ErrorKind::PermissionDenied);
	set_mode(&path, 0o600);
	assert_eq!(record_list(&scratch), ["none+"]);
}

#[test]
fn concurrent_changes_lose_none() {
	const WRITER_COUNT: usize = 8;
	const ROUND_COUNT: usize = 50;
	let scratch = ScratchStore::new().unwrap();
	let add_one = |entry: Option<&[u8]>| {
		let count: usize = entry.map_or(0, |byte_list| text(Some(byte_list)).parse().unwrap());
		(count + 1).to_string().into_bytes()
	};
	thread::scope(|scope| {
		for _ in 0..WRITER_COUNT {
			let store = ScratchStore::reopened(scratch.store.root());
			drop(scope.spawn(move || {
				for _ in 0..ROUND_COUNT {
					store
						.change_record(&sample_key("lint"), &add_one, NOW)
						.unwrap();
				}
			}));
		}
	});
	assert_eq!(
		record_list(&scratch),
		[(WRITER_COUNT * ROUND_COUNT).to_string()]
	);
}
