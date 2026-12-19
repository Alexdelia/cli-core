use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use futures::future::join;
use tempfile::TempDir;

use super::{Directory, Failure, Holder};
use crate::test_support::FakeClock;

fn directory() -> (TempDir, Directory) {
	let sandbox = TempDir::new().unwrap();
	let directory = Directory::new(sandbox.path());
	(sandbox, directory)
}

fn current(owner: &str) -> Holder {
	Holder::current(owner)
}

#[test]
fn duplicate_acquire_reports_live_holder_and_release_frees_it() {
	let (_sandbox, directory) = directory();
	let initial_holder = current("run-a");
	let lease = directory.try_acquire("work.lock", &initial_holder).unwrap();
	let second_holder = current("run-b");
	assert_eq!(
		directory
			.try_acquire("work.lock", &second_holder)
			.unwrap_err(),
		Failure::Held {
			holder: Some(initial_holder.clone()),
			key: "work.lock".to_owned(),
		}
	);
	assert_eq!(directory.holder("work.lock").unwrap(), Some(initial_holder));
	lease.release();
	assert_eq!(directory.holder("work.lock").unwrap(), None);
	let acquired = directory.try_acquire("work.lock", &second_holder).unwrap();
	assert_eq!(acquired.holder(), &second_holder);
	drop(acquired);
	let again = directory
		.try_acquire("work.lock", &current("run-c"))
		.unwrap();
	assert_eq!(again.holder().owner(), "run-c");
}

#[test]
fn shared_lease_coexists_and_excludes_exclusive_acquire() {
	let (_sandbox, directory) = directory();
	let first_holder = current("run-a");
	let lease = directory.try_acquire("work.lock", &first_holder).unwrap();
	assert!(directory.try_shared("work.lock").unwrap().is_none());
	drop(lease);
	let shared = directory.try_shared("work.lock").unwrap().unwrap();
	assert_eq!(
		directory
			.try_acquire("work.lock", &current("run-b"))
			.unwrap_err(),
		Failure::Held {
			holder: None,
			key: "work.lock".to_owned(),
		}
	);
	shared.release();
	let second = directory
		.try_acquire("work.lock", &current("run-b"))
		.unwrap();
	assert_eq!(second.holder().owner(), "run-b");
}

#[test]
fn keys_are_separate_and_invalid_keys_are_refused() {
	let (_sandbox, directory) = directory();
	let holder = current("run-a");
	let first = directory.try_acquire("first.lock", &holder).unwrap();
	let second = directory
		.try_acquire("nested/second.lock", &holder)
		.unwrap();
	assert_ne!(first.path(), second.path());
	assert_eq!(
		directory.path("../escape").unwrap_err(),
		Failure::InvalidKey {
			key: "../escape".to_owned(),
		}
	);
	assert_eq!(
		directory.path("").unwrap_err(),
		Failure::InvalidKey { key: String::new() }
	);
}

#[test]
fn holder_owner_round_trips_newlines() {
	let (_sandbox, directory) = directory();
	let holder = current("line one\nline two");
	let lease = directory.try_acquire("work.lock", &holder).unwrap();
	assert_eq!(directory.holder("work.lock").unwrap(), Some(holder));
	assert_eq!(lease.holder().owner(), "line one\nline two");
}

#[test]
fn other_thread_sees_held_lease_until_release() {
	let (_sandbox, directory) = directory();
	let first_holder = current("run-a");
	let lease = directory.try_acquire("work.lock", &first_holder).unwrap();
	let second_holder = current("run-b");
	let error = thread::scope(|scope| {
		scope
			.spawn(|| directory.try_acquire("work.lock", &second_holder))
			.join()
			.unwrap()
	})
	.unwrap_err();
	assert_eq!(
		error,
		Failure::Held {
			holder: Some(first_holder),
			key: "work.lock".to_owned(),
		}
	);
	drop(lease);
	drop(directory.try_acquire("work.lock", &second_holder).unwrap());
}

#[tokio::test]
async fn wait_acquires_after_release() {
	let (_sandbox, directory) = directory();
	let clock = FakeClock::new();
	let clock_control = clock.clone();
	let first_holder = current("run-a");
	let lease = directory.try_acquire("work.lock", &first_holder).unwrap();
	let second_holder = current("run-b");
	let cancelled = || false;
	let acquire = directory.acquire("work.lock", &second_holder, &clock, &cancelled);
	let control = async move {
		drop(lease);
		clock_control.advance(Duration::from_millis(100));
	};
	let (result, ()) = join(acquire, control).await;
	let acquired = result.unwrap();
	assert_eq!(acquired.holder(), &second_holder);
}

#[tokio::test]
async fn wait_cancels_after_sleeping() {
	let (_sandbox, directory) = directory();
	let clock = FakeClock::new();
	let clock_control = clock.clone();
	let first_holder = current("run-a");
	let lease = directory.try_acquire("work.lock", &first_holder).unwrap();
	let second_holder = current("run-b");
	let cancelled_flag = AtomicBool::new(false);
	let cancelled_flag_ref = &cancelled_flag;
	let cancelled = || cancelled_flag_ref.load(Ordering::SeqCst);
	let acquire = directory.acquire("work.lock", &second_holder, &clock, &cancelled);
	let control = async move {
		cancelled_flag_ref.store(true, Ordering::SeqCst);
		clock_control.advance(Duration::from_millis(100));
	};
	let (result, ()) = join(acquire, control).await;
	assert_eq!(result.unwrap_err(), Failure::Cancelled);
	drop(lease);
}
