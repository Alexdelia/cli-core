use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::time::Duration;

use crate::SweepReport;
use crate::test_support::{NOW, ScratchStore, mode, sample_key, set_age, set_mode};

const DAY: Duration = Duration::from_hours(24);
const SECOND: Duration = Duration::from_secs(1);
const WEEK: Duration = Duration::from_hours(168);

#[test]
fn sweep_is_due_when_the_last_is_older_than_a_day() {
	let scratch = ScratchStore::new().unwrap();
	assert!(scratch.store.sweep_due(NOW));
	scratch.store.put_value(&sample_key("lint"), b"").unwrap();
	assert!(scratch.store.sweep_due(NOW));
	let _: SweepReport = scratch.store.sweep(NOW, WEEK).unwrap();
	assert!(!scratch.store.sweep_due(NOW));
	assert!(!scratch.store.sweep_due(NOW + DAY));
	assert!(scratch.store.sweep_due(NOW + DAY + SECOND));
	assert_eq!(mode(&scratch.version_dir().join("sweep")), 0o600);
}

#[test]
fn sweep_dated_after_now_or_unreadable_is_due() {
	let scratch = ScratchStore::new().unwrap();
	scratch.store.put_value(&sample_key("lint"), b"").unwrap();
	let _: SweepReport = scratch.store.sweep(NOW, WEEK).unwrap();
	assert!(scratch.store.sweep_due(NOW - SECOND));
	let stamp = scratch.version_dir().join("sweep");
	for content in [b"garbage".as_slice(), &[0xFF]] {
		fs::write(&stamp, content).unwrap();
		assert!(scratch.store.sweep_due(NOW));
	}
}

#[test]
fn linked_stamp_is_replaced_and_its_target_stays_untouched() {
	let scratch = ScratchStore::new().unwrap();
	scratch.store.put_value(&sample_key("lint"), b"").unwrap();
	let elsewhere = scratch.dir.path().join("elsewhere");
	fs::write(&elsewhere, NOW.to_string()).unwrap();
	let stamp = scratch.version_dir().join("sweep");
	symlink(&elsewhere, &stamp).unwrap();
	assert!(scratch.store.sweep_due(NOW));
	let _: SweepReport = scratch.store.sweep(NOW + DAY, WEEK).unwrap();
	assert!(!stamp.is_symlink());
	assert_eq!(fs::read_to_string(&elsewhere).unwrap(), NOW.to_string());
}

#[test]
fn sweep_that_cannot_be_dated_removes_what_is_expired_and_is_an_error() {
	let scratch = ScratchStore::new().unwrap();
	let [old, young] = ["old", "young"].map(sample_key);
	for key in [old, young] {
		scratch.store.put_value(&key, b"").unwrap();
	}
	set_age(&scratch.entry("value", &old), NOW, WEEK + SECOND);
	set_age(&scratch.entry("value", &young), NOW, WEEK);
	set_mode(&scratch.version_dir(), 0o500);
	let outcome = scratch.store.sweep(NOW, WEEK);
	set_mode(&scratch.version_dir(), 0o700);
	assert_eq!(outcome.unwrap_err().kind(), ErrorKind::PermissionDenied);
	assert!(scratch.store.sweep_due(NOW));
	assert_eq!(scratch.store.value(&old, NOW).unwrap(), None);
	assert!(scratch.store.value(&young, NOW).unwrap().is_some());
}

#[test]
fn sweep_is_dated_once_the_removal_made_it_possible() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	scratch.store.put_value(&key, b"").unwrap();
	set_age(&scratch.entry("value", &key), NOW, SECOND);
	let blocker = scratch.version_dir().join("sweep");
	fs::create_dir_all(&blocker).unwrap();
	let expired = blocker.join("expired");
	fs::write(&expired, "").unwrap();
	set_age(&expired, NOW, WEEK + SECOND);
	let report = scratch.store.sweep(NOW, WEEK).unwrap();
	assert_eq!((report.removed.file_count, report.kept.file_count), (1, 1));
	assert!(!scratch.store.sweep_due(NOW));
}

#[test]
fn sweeping_a_store_never_written_creates_nothing() {
	let scratch = ScratchStore::new().unwrap();
	let report = scratch.store.sweep(NOW, WEEK).unwrap();
	assert_eq!(report.removed.file_count + report.kept.file_count, 0);
	assert!(!scratch.store.root().exists());
}
