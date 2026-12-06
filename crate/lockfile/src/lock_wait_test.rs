use std::fs::{self, File};
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use rustix::fs::{FlockOperation, flock};
use rustix::io::Errno;

use crate::lock_wait::{LockWait, Waiter, acquired, all_acquired, held, locked};
use crate::test_support::{START, paused_runtime};

const WAIT: Duration = Duration::from_mins(10);

fn locked_file(dir: &Path) -> (File, File) {
	let path = dir.join(".cargo-lock");
	let holder = File::create(&path).unwrap();
	flock(&holder, FlockOperation::NonBlockingLockExclusive).unwrap();
	(holder, File::open(&path).unwrap())
}

#[test]
fn seed_waits_for_cargo_lock() {
	let dir = tempfile::tempdir().unwrap();
	let (holder, waiter) = locked_file(dir.path());
	paused_runtime().unwrap().block_on(async {
		let clock = SystemClock::at(START);
		let release = async {
			clock.sleep(Duration::from_secs(100)).await;
			drop(holder);
		};
		let waiting = Waiter {
			clock: &clock,
			cancelled: &|| false,
		};
		let (taken, ()) = tokio::join!(acquired(&waiter, &waiting, WAIT), release);
		assert_eq!(taken.unwrap(), LockWait::Taken);
		assert!(clock.elapsed() >= Duration::from_secs(100));
		assert!(clock.elapsed() < Duration::from_secs(101));
	});
}

#[test]
fn seed_gives_up_after_the_source_wait() {
	let dir = tempfile::tempdir().unwrap();
	let (_holder, waiter) = locked_file(dir.path());
	paused_runtime().unwrap().block_on(async {
		let clock = SystemClock::at(START);
		let waiting = Waiter {
			clock: &clock,
			cancelled: &|| false,
		};
		let held = acquired(&waiter, &waiting, WAIT).await.unwrap();
		assert_eq!(held, LockWait::Held);
		assert!(clock.elapsed() >= WAIT);
		assert!(clock.elapsed() < WAIT + Duration::from_secs(1));
	});
}

#[test]
fn wait_only_would_block_means_held() {
	assert_eq!(held(Errno::WOULDBLOCK).unwrap(), LockWait::Held);
	assert_eq!(
		held(Errno::NOLCK).unwrap_err().raw_os_error(),
		Some(Errno::NOLCK.raw_os_error())
	);
}

#[test]
fn fresh_lock_is_private_to_its_owner() {
	let dir = tempfile::tempdir().unwrap();
	let lock = dir.path().join("nested/synthetic.lock");
	paused_runtime().unwrap().block_on(async {
		let clock = SystemClock::at(START);
		let waiter = Waiter {
			clock: &clock,
			cancelled: &|| false,
		};
		drop(locked(&lock, &waiter, Duration::ZERO).await.unwrap());
	});
	let mode = fs::metadata(&lock).unwrap().permissions().mode();
	assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn waiter_debug_hides_its_closures() {
	let clock = SystemClock::at(START);
	let waiter = Waiter {
		clock: &clock,
		cancelled: &|| false,
	};
	assert_eq!(format!("{waiter:?}"), "Waiter { .. }");
}

#[test]
fn cancelled_wait_stops_polling() {
	let dir = tempfile::tempdir().unwrap();
	let (_holder, file) = locked_file(dir.path());
	paused_runtime().unwrap().block_on(async {
		let clock = SystemClock::at(START);
		let waiter = Waiter {
			clock: &clock,
			cancelled: &|| true,
		};
		let outcome = acquired(&file, &waiter, WAIT).await.unwrap();
		assert_eq!(outcome, LockWait::Cancelled);
		assert_eq!(clock.elapsed(), Duration::ZERO);
	});
}

#[test]
fn locked_maps_held_and_cancelled_to_errors() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("work.lock");
	let holder = File::create(&path).unwrap();
	flock(&holder, FlockOperation::NonBlockingLockExclusive).unwrap();
	paused_runtime().unwrap().block_on(async {
		let clock = SystemClock::at(START);
		let patient = Waiter {
			clock: &clock,
			cancelled: &|| false,
		};
		let timed_out = locked(&path, &patient, Duration::ZERO).await.unwrap_err();
		assert_eq!(timed_out.kind(), io::ErrorKind::TimedOut);
		let impatient = Waiter {
			clock: &clock,
			cancelled: &|| true,
		};
		let interrupted = locked(&path, &impatient, WAIT).await.unwrap_err();
		assert_eq!(interrupted.kind(), io::ErrorKind::Interrupted);
	});
}

#[test]
fn all_acquired_stops_at_the_first_lock_not_taken() {
	let dir = tempfile::tempdir().unwrap();
	let (_first_holder, first) = locked_file(dir.path());
	let free_path = dir.path().join("free.lock");
	let free = File::create(&free_path).unwrap();
	paused_runtime().unwrap().block_on(async {
		let clock = SystemClock::at(START);
		let waiter = Waiter {
			clock: &clock,
			cancelled: &|| false,
		};
		let blocked = all_acquired(&waiter, vec![(&free, WAIT), (&first, Duration::ZERO)])
			.await
			.unwrap();
		assert_eq!(blocked, LockWait::Held);
		let all_free = all_acquired(&waiter, vec![(&free, WAIT)]).await.unwrap();
		assert_eq!(all_free, LockWait::Taken);
	});
}

#[test]
fn locked_fails_when_the_lock_cannot_be_created() {
	let dir = tempfile::tempdir().unwrap();
	let blocker = dir.path().join("blocker");
	fs::write(&blocker, b"").unwrap();
	paused_runtime().unwrap().block_on(async {
		let clock = SystemClock::at(START);
		let waiter = Waiter {
			clock: &clock,
			cancelled: &|| false,
		};
		let under_file = locked(&blocker.join("work.lock"), &waiter, Duration::ZERO).await;
		assert_eq!(under_file.unwrap_err().kind(), io::ErrorKind::AlreadyExists);
		let as_directory = locked(dir.path(), &waiter, Duration::ZERO).await;
		assert_eq!(
			as_directory.unwrap_err().kind(),
			io::ErrorKind::IsADirectory
		);
		let as_root = locked(Path::new("/"), &waiter, Duration::ZERO).await;
		assert_eq!(as_root.unwrap_err().kind(), io::ErrorKind::IsADirectory);
	});
}
