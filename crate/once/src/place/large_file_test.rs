use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::Path;

use crate::test_support::{NOW, ScratchStore, sample_key, sample_run};
use crate::{FlightHolder, Key};

const FAR_TOO_LARGE: u64 = 0x1000_0001;
const LARGEST_FILE: usize = 0x1000_0000;
const LITTLE: u64 = 0x10_0000;

fn read_byte_count() -> u64 {
	fs::read_to_string("/proc/self/io")
		.unwrap()
		.lines()
		.find_map(|line| line.strip_prefix("rchar: "))
		.unwrap()
		.parse()
		.unwrap()
}

fn enlarge(path: &Path) {
	let file = File::options()
		.create(true)
		.truncate(false)
		.write(true)
		.open(path)
		.unwrap();
	file.set_len(FAR_TOO_LARGE).unwrap();
}

fn scratch_with_large_file_list(key: &Key) -> ScratchStore {
	let scratch = ScratchStore::new().unwrap();
	for area in ["value", "record", "ledger"] {
		enlarge(&scratch.foreign(area, key));
	}
	enlarge(&scratch.version_dir().join("sweep"));
	scratch
}

#[test]
fn file_over_the_limit_is_absent_without_being_read() {
	let key = sample_key("lint");
	let scratch = scratch_with_large_file_list(&key);
	let lead = scratch
		.store
		.flight(&key)
		.try_lead(&sample_run("first"))
		.unwrap()
		.unwrap();
	enlarge(&scratch.entry("flight", &key));
	let before = read_byte_count();
	assert_eq!(scratch.store.value(&key, NOW).unwrap(), None);
	assert_eq!(
		scratch.store.record_list(&key).unwrap(),
		Vec::<Vec<u8>>::new()
	);
	assert!(scratch.store.ledger(&key).unwrap().is_empty());
	assert!(scratch.store.sweep_due(NOW));
	assert_eq!(
		scratch.store.flight(&key).holder().unwrap(),
		Some(FlightHolder::Unnamed)
	);
	let read = read_byte_count().saturating_sub(before);
	assert!(read < LITTLE, "{read} bytes read");
	drop(lead);
}

#[test]
fn file_over_the_limit_is_replaced_by_the_next_write() {
	let key = sample_key("lint");
	let scratch = scratch_with_large_file_list(&key);
	let store = &scratch.store;
	store.put_value(&key, b"verdict").unwrap();
	assert_eq!(
		store.value(&key, NOW).unwrap().as_deref(),
		Some(b"verdict".as_slice())
	);
	store.push_record(&key, b"run", 3, NOW).unwrap();
	assert_eq!(store.record_list(&key).unwrap(), [b"run"]);
	store.ledger(&key).unwrap().add(&[key]).unwrap();
	let ledger = store.ledger(&key).unwrap();
	assert_eq!((ledger.len(), ledger.contains(&key)), (1, true));
}

#[test]
fn value_that_could_not_be_read_back_is_refused() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let error = scratch
		.store
		.put_value(&key, &vec![0; LARGEST_FILE])
		.unwrap_err();
	assert_eq!(error.kind(), ErrorKind::FileTooLarge);
	assert!(!scratch.store.root().exists());
}
