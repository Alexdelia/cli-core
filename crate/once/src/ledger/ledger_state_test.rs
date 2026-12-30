use std::fs;
use std::io::ErrorKind;
use std::time::Duration;

use jiff::Timestamp;

use super::LedgerState;
use crate::Key;
use crate::test_support::{NOW, ScratchStore, sample_key, set_age, set_mode};

const DAY: Duration = Duration::from_hours(24);

fn state(scratch: &ScratchStore, now: Timestamp) -> Option<LedgerState> {
	scratch
		.store
		.ledger_state(&sample_key("lint"), now)
		.unwrap()
}

fn with_key(name: &str) -> ScratchStore {
	let scratch = ScratchStore::new().unwrap();
	add(&scratch, name);
	scratch
}

fn add(scratch: &ScratchStore, name: &str) {
	let mut ledger = scratch.store.ledger(&sample_key("lint")).unwrap();
	ledger.add(&[sample_key(name)]).unwrap();
	set_age(
		&scratch.entry("ledger", &sample_key("lint")),
		NOW,
		Duration::ZERO,
	);
}

#[test]
fn absent_ledger_has_no_state_and_is_not_created() {
	let scratch = ScratchStore::new().unwrap();
	assert_eq!(state(&scratch, NOW), None);
	assert!(!scratch.store.root().exists());
}

#[test]
fn unreadable_ledger_is_an_error() {
	let scratch = with_key("good");
	let work = sample_key("lint");
	set_mode(&scratch.entry("ledger", &work), 0o000);
	let error = scratch.store.ledger_state(&work, NOW).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

#[test]
fn state_stays_while_the_ledger_is_only_read() {
	let scratch = with_key("good");
	let before = state(&scratch, NOW).unwrap();
	assert_eq!(scratch.store.ledger(&sample_key("lint")).unwrap().len(), 1);
	assert_eq!(state(&scratch, NOW), Some(before));
	assert_eq!(
		state(&scratch, NOW).unwrap().to_string(),
		before.to_string()
	);
}

#[test]
fn appended_key_changes_the_state_and_its_text() {
	let scratch = with_key("good");
	let before = state(&scratch, NOW).unwrap();
	add(&scratch, "bad");
	let after = state(&scratch, NOW).unwrap();
	assert_ne!(after, before);
	assert_ne!(after.to_string(), before.to_string());
}

#[test]
fn replaced_ledger_of_the_same_size_and_age_has_another_state() {
	let scratch = with_key("good");
	let before = state(&scratch, NOW).unwrap();
	let path = scratch.entry("ledger", &sample_key("lint"));
	let copy = path.with_extension("copy");
	let mut content = fs::read(&path).unwrap();
	content[..Key::BYTE_COUNT].copy_from_slice(&sample_key("bad").to_byte_array());
	fs::write(&copy, content).unwrap();
	fs::rename(&copy, &path).unwrap();
	set_age(&path, NOW, Duration::ZERO);
	assert_ne!(state(&scratch, NOW), Some(before));
}

#[test]
fn ledger_older_than_a_day_has_no_state_until_it_is_loaded() {
	let scratch = with_key("good");
	assert!(state(&scratch, NOW + DAY).is_some());
	let path = scratch.entry("ledger", &sample_key("lint"));
	set_age(&path, NOW, DAY + Duration::from_secs(1));
	assert_eq!(state(&scratch, NOW), None);
	assert_eq!(scratch.store.ledger(&sample_key("lint")).unwrap().len(), 1);
	assert!(state(&scratch, NOW).is_some());
}
