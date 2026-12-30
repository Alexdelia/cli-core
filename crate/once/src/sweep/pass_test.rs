use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::test_support::{NOW, ScratchStore, sample_key, sample_run, set_age, set_mode};
use crate::{FlightLead, StoreSize, SweepReport};

const SECOND: Duration = Duration::from_secs(1);
const TEMPORARY_AGE: Duration = Duration::from_hours(1);
const WEEK: Duration = Duration::from_hours(168);

fn filled(scratch: &ScratchStore, name: &str) -> [PathBuf; 4] {
	let key = sample_key(name);
	let store = &scratch.store;
	store.put_value(&key, b"verdict").unwrap();
	store.push_record(&key, b"verdict", 3, NOW).unwrap();
	store.ledger(&key).unwrap().add(&[key]).unwrap();
	drop(store.flight(&key).try_lead(&sample_run(name)).unwrap());
	["value", "record", "ledger", "flight"].map(|area| scratch.entry(area, &key))
}

fn held(scratch: &ScratchStore, name: &str) -> (FlightLead, PathBuf) {
	let key = sample_key(name);
	let flight = scratch.store.flight(&key);
	let lead = flight.try_lead(&sample_run(name)).unwrap().unwrap();
	(lead, scratch.entry("flight", &key))
}

fn size_of(path_list: &[PathBuf]) -> StoreSize {
	StoreSize {
		byte_count: path_list
			.iter()
			.map(|path| {
				fs::symlink_metadata(path)
					.unwrap()
					.blocks()
					.saturating_mul(512)
			})
			.sum(),
		file_count: u64::try_from(path_list.len()).unwrap(),
	}
}

fn age_every(path_list: &[PathBuf], age: Duration) {
	for path in path_list {
		set_age(path, NOW, age);
	}
}

fn shard(path: &Path) -> &Path {
	path.parent().unwrap()
}

#[test]
fn sweep_removes_only_what_is_older_than_the_retention() {
	let scratch = ScratchStore::new().unwrap();
	let old = filled(&scratch, "old");
	let young = filled(&scratch, "young");
	age_every(&old, WEEK + SECOND);
	age_every(&young, WEEK);
	let (removed, kept) = (size_of(&old), size_of(&young));
	let report = scratch.store.sweep(NOW, WEEK).unwrap();
	assert_eq!(report.removed, removed);
	assert_eq!(report.kept, kept);
	assert_eq!(scratch.store.size().unwrap(), kept);
	assert!(old.iter().all(|path| !shard(path).exists()));
	assert!(young.iter().all(|path| path.exists()));
	let key = sample_key("old");
	assert_eq!(scratch.store.value(&key, NOW).unwrap(), None);
	assert!(scratch.store.ledger(&key).unwrap().is_empty());
	assert_eq!(
		scratch.store.record_list(&key).unwrap(),
		Vec::<Vec<u8>>::new()
	);
}

#[test]
fn held_flight_survives_sweep_and_clear() {
	let scratch = ScratchStore::new().unwrap();
	let (lead, path) = held(&scratch, "lint");
	set_age(&path, NOW, WEEK + SECOND);
	let kept = scratch.store.sweep(NOW, WEEK).unwrap().kept;
	assert_eq!(kept.file_count, 1);
	assert_eq!(scratch.store.clear().unwrap(), StoreSize::default());
	assert_eq!(scratch.store.size().unwrap(), kept);
	drop(lead);
	assert_eq!(scratch.store.clear().unwrap().file_count, 1);
	assert!(!path.exists());
}

#[test]
fn only_the_text_of_a_crashed_run_is_blanked_before_its_file_goes() {
	let scratch = ScratchStore::new().unwrap();
	let content_after_clear = ["flight", "ledger"].map(|area| {
		let path = scratch.foreign(area, &sample_key("lint"));
		fs::write(&path, "crashed").unwrap();
		let other_name = scratch.dir.path().join(area);
		fs::hard_link(&path, &other_name).unwrap();
		assert_eq!(scratch.store.clear().unwrap().file_count, 1);
		fs::read_to_string(&other_name).unwrap()
	});
	assert_eq!(content_after_clear, ["", "crashed"]);
}

#[test]
fn temporary_file_goes_after_an_hour_whatever_the_retention() {
	let scratch = ScratchStore::new().unwrap();
	let value = scratch.foreign("value", &sample_key("lint"));
	let [old, young] = [".temporary-old", ".temporary-young"].map(|name| {
		let path = shard(&value).join(name);
		fs::write(&path, "partial").unwrap();
		path
	});
	set_age(&old, NOW, TEMPORARY_AGE + SECOND);
	set_age(&young, NOW, TEMPORARY_AGE);
	for retention in [WEEK, Duration::ZERO] {
		let _: SweepReport = scratch.store.sweep(NOW, retention).unwrap();
		assert!(!old.exists());
		assert!(young.exists());
	}
}

#[test]
fn clear_removes_everything_but_the_root() {
	let scratch = ScratchStore::new().unwrap();
	assert_eq!(scratch.store.clear().unwrap(), StoreSize::default());
	let entry_list = filled(&scratch, "lint");
	let expected = size_of(&entry_list);
	let _: SweepReport = scratch.store.sweep(NOW, WEEK * 9999).unwrap();
	assert_eq!(scratch.store.size().unwrap(), expected);
	assert_eq!(scratch.store.clear().unwrap(), expected);
	assert_eq!(scratch.store.size().unwrap(), StoreSize::default());
	assert_eq!(fs::read_dir(scratch.store.root()).unwrap().count(), 0);
}

#[test]
fn file_that_cannot_be_removed_stops_no_other_removal_and_is_an_error() {
	let scratch = ScratchStore::new().unwrap();
	let stuck_list = ["a", "b"].map(|name| filled(&scratch, name)[0].clone());
	let removable = filled(&scratch, "c");
	for stuck in &stuck_list {
		set_mode(stuck, 0o000);
	}
	let error = scratch.store.clear().unwrap_err();
	assert_eq!(error.kind(), ErrorKind::PermissionDenied);
	assert!(stuck_list.iter().all(|path| path.exists()));
	assert!(removable.iter().all(|path| !path.exists()));
}
