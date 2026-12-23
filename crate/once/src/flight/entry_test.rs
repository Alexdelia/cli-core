use std::cell::Cell;
use std::fs::{self, File};
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::time::Duration;

use clock::{Clock as _, ManualClock, SystemClock};
use lockfile::{FlockCall, LockFile, SystemFlock};
use rustix::fs::FlockOperation;
use rustix::io::Errno;

use crate::FlightHolder;
use crate::test_support::{NOW, ScratchStore, sample_key, sample_run, set_mode};

#[derive(Debug, Default)]
struct RefusedOnce {
	is_refused: Cell<bool>,
}

impl FlockCall for RefusedOnce {
	fn flock(&self, file: &File, operation: FlockOperation) -> Result<(), Errno> {
		if self.is_refused.replace(true) {
			SystemFlock.flock(file, operation)
		} else {
			Err(Errno::WOULDBLOCK)
		}
	}
}

#[test]
fn lead_refused_by_a_passing_probe_is_tried_again() {
	let scratch = ScratchStore::new().unwrap();
	let flight = scratch.store.flight(&sample_key("lint"));
	let lead_after_refusal =
		|label| flight.try_lead_with(&sample_run(label), &RefusedOnce::default());
	let lead = lead_after_refusal("first").unwrap();
	assert!(lead.is_some());
	assert!(lead_after_refusal("second").unwrap().is_none());
}

#[tokio::test(start_paused = true)]
async fn follower_is_released_within_one_poll_of_the_drop() {
	let scratch = ScratchStore::new().unwrap();
	let flight = scratch.store.flight(&sample_key("lint"));
	let lead = flight.try_lead(&sample_run("first")).unwrap().unwrap();
	let clock = SystemClock::at(NOW);
	let landing = async {
		clock.sleep(Duration::from_millis(1050)).await;
		drop(lead);
	};
	let (released, ()) = tokio::join!(flight.released(&clock), landing);
	released.unwrap();
	assert_eq!(clock.elapsed().as_millis().div_euclid(100), 11);
}

#[tokio::test]
async fn free_flight_is_released_at_once() {
	let scratch = ScratchStore::new().unwrap();
	let clock = ManualClock::at(NOW);
	let flight = scratch.store.flight(&sample_key("lint"));
	flight.released(&clock).await.unwrap();
	drop(flight.try_lead(&sample_run("first")).unwrap().unwrap());
	flight.released(&clock).await.unwrap();
	assert_eq!(clock.elapsed(), Duration::ZERO);
}

#[tokio::test]
async fn flight_that_cannot_be_probed_is_an_error() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let path = scratch.foreign("flight", &key);
	fs::write(&path, "").unwrap();
	set_mode(&path, 0o400);
	let clock = ManualClock::at(NOW);
	let error = scratch
		.store
		.flight(&key)
		.released(&clock)
		.await
		.unwrap_err();
	assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

#[test]
fn held_flight_without_a_readable_run_is_unnamed() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let lock = LockFile::exclusive(&scratch.foreign("flight", &key)).unwrap();
	let flight = scratch.store.flight(&key);
	for text in ["", r#"{"label":"fir"#] {
		lock.rewrite(text.as_bytes()).unwrap();
		assert_eq!(flight.holder().unwrap(), Some(FlightHolder::Unnamed));
	}
}

#[test]
fn linked_flight_is_free_and_its_target_stays_untouched() {
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let elsewhere = scratch.dir.path().join("elsewhere");
	fs::write(&elsewhere, "foreign").unwrap();
	let foreign_lock = LockFile::exclusive(&elsewhere).unwrap();
	symlink(&elsewhere, scratch.foreign("flight", &key)).unwrap();
	let flight = scratch.store.flight(&key);
	assert_eq!(flight.holder().unwrap(), None);
	drop(flight.try_lead(&sample_run("first")).unwrap().unwrap());
	assert_eq!(fs::read_to_string(&elsewhere).unwrap(), "foreign");
	drop(foreign_lock);
}
