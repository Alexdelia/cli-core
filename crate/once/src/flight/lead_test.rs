use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::ffi::OsStringExt as _;
use std::path::PathBuf;
use std::sync::Barrier;
use std::thread;

use crate::test_support::{ScratchStore, mode, sample_key, sample_run, set_mode};
use crate::{FlightHolder, FlightRun};

#[test]
fn only_one_lead_at_a_time_even_inside_one_process() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let flight = scratch.store.flight(&key);
	assert_eq!(flight.holder().unwrap(), None);
	assert!(!scratch.store.root().exists());
	let lead = flight.try_lead(&sample_run("first")).unwrap().unwrap();
	let other_store = ScratchStore::reopened(scratch.store.root());
	for same in [scratch.store.flight(&key), other_store.flight(&key)] {
		assert!(same.try_lead(&sample_run("second")).unwrap().is_none());
		assert_eq!(
			same.holder().unwrap(),
			Some(FlightHolder::Named(sample_run("first")))
		);
	}
	let other_flight = scratch.store.flight(&sample_key("test"));
	drop(other_flight.try_lead(&sample_run("test")).unwrap().unwrap());
	drop(lead);
	assert_eq!(flight.holder().unwrap(), None);
	let next = flight.try_lead(&sample_run("second")).unwrap().unwrap();
	assert_eq!(
		flight.holder().unwrap(),
		Some(FlightHolder::Named(sample_run("second")))
	);
	drop(next);
}

#[test]
fn dropped_lead_blanks_its_private_file() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let lead = scratch
		.store
		.flight(&key)
		.try_lead(&sample_run("first"))
		.unwrap()
		.unwrap();
	let path = scratch.entry("flight", &key);
	assert_eq!(mode(&path), 0o600);
	assert_eq!(
		fs::read_to_string(&path).unwrap(),
		r#"{"label":"first","pid":42,"run_dir":"/run/demo/first","started":"2033-05-18T03:33:20Z"}"#
	);
	drop(lead);
	assert_eq!(fs::read(&path).unwrap(), b"");
}

#[test]
fn text_left_by_a_crashed_lead_names_no_one() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let text = serde_json::to_string(&sample_run("crashed")).unwrap();
	fs::write(scratch.foreign("flight", &key), text).unwrap();
	let flight = scratch.store.flight(&key);
	assert_eq!(flight.holder().unwrap(), None);
	let lead = flight.try_lead(&sample_run("a")).unwrap().unwrap();
	assert_eq!(
		flight.holder().unwrap(),
		Some(FlightHolder::Named(sample_run("a")))
	);
	drop(lead);
}

#[test]
fn run_folder_of_any_byte_is_told_to_the_others() {
	let scratch = ScratchStore::new().unwrap();
	let flight = scratch.store.flight(&sample_key("lint"));
	let run = FlightRun {
		run_dir: PathBuf::from(OsString::from_vec(b"/run/\xff\n".to_vec())),
		..sample_run("first")
	};
	let lead = flight.try_lead(&run).unwrap().unwrap();
	assert_eq!(flight.holder().unwrap(), Some(FlightHolder::Named(run)));
	drop(lead);
}

#[test]
fn text_that_names_no_run_leaves_the_lead_unnamed() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let flight = scratch.store.flight(&key);
	let lead = flight.try_lead(&sample_run("first")).unwrap().unwrap();
	for text in ["", "garbage", r#"{"label":"first","run_dir":7}"#] {
		fs::write(scratch.entry("flight", &key), text).unwrap();
		assert_eq!(flight.holder().unwrap(), Some(FlightHolder::Unnamed));
	}
	drop(lead);
}

#[test]
fn lead_that_cannot_open_its_file_is_an_error() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let path = scratch.foreign("flight", &key);
	fs::write(&path, "").unwrap();
	let flight = scratch.store.flight(&key);
	for mode in [0o000, 0o400] {
		set_mode(&path, mode);
		let error = flight.try_lead(&sample_run("first")).unwrap_err();
		assert_eq!(error.kind(), ErrorKind::PermissionDenied);
		let unprobed = flight.holder().unwrap_err();
		assert_eq!(unprobed.kind(), ErrorKind::PermissionDenied);
	}
}

#[test]
fn one_of_many_concurrent_leads_wins() {
	const LEAD_COUNT: usize = 8;
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let barrier = Barrier::new(LEAD_COUNT);
	let lead_list = thread::scope(|scope| {
		[(); LEAD_COUNT]
			.map(|()| {
				scope.spawn(|| {
					let flight = ScratchStore::reopened(scratch.store.root()).flight(&key);
					let _ready = barrier.wait();
					flight.try_lead(&sample_run("first")).unwrap()
				})
			})
			.map(|handle| handle.join().unwrap())
	});
	assert_eq!(lead_list.iter().flatten().count(), 1);
}
