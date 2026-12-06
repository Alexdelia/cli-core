use std::fs::{self, File, TryLockError};
use std::io;
use std::os::unix::fs::symlink;

use rustix::fs::{CWD, Mode, mkfifoat};
use rustix::io::Errno;

use super::liveness::{busy, is_live};

#[test]
fn run_dir_without_a_lock_is_not_live() {
	let tmp = tempfile::tempdir().unwrap();
	assert!(!is_live(tmp.path()).unwrap());
}

#[test]
fn run_dir_with_a_held_lock_is_live_until_released() {
	let tmp = tempfile::tempdir().unwrap();
	let holder = File::create(tmp.path().join("run.lock")).unwrap();
	holder.try_lock().unwrap();
	assert!(is_live(tmp.path()).unwrap());
	assert!(is_live(tmp.path()).unwrap());
	drop(holder);
	assert!(!is_live(tmp.path()).unwrap());
}

#[test]
fn probing_a_free_lock_leaves_it_free() {
	let tmp = tempfile::tempdir().unwrap();
	let lock = tmp.path().join("run.lock");
	fs::write(&lock, "").unwrap();
	assert!(!is_live(tmp.path()).unwrap());
	let writer = File::open(&lock).unwrap();
	writer.try_lock().unwrap();
}

#[test]
fn symlinked_lock_is_an_error() {
	let tmp = tempfile::tempdir().unwrap();
	let target = tmp.path().join("target");
	fs::write(&target, "").unwrap();
	symlink(&target, tmp.path().join("run.lock")).unwrap();
	let _refused = is_live(tmp.path()).unwrap_err();
}

#[test]
fn only_would_block_means_live() {
	assert!(busy(TryLockError::WouldBlock).unwrap());
	let other = TryLockError::Error(io::Error::from_raw_os_error(Errno::NOLCK.raw_os_error()));
	assert_eq!(
		busy(other).unwrap_err().raw_os_error(),
		Some(Errno::NOLCK.raw_os_error())
	);
}

#[test]
fn fifo_planted_as_the_lock_does_not_block_the_probe() {
	let tmp = tempfile::tempdir().unwrap();
	mkfifoat(CWD, tmp.path().join("run.lock"), Mode::from_raw_mode(0o600)).unwrap();
	assert!(!is_live(tmp.path()).unwrap());
}
