use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use rustix::fs::FlockOperation;
use rustix::io::Errno;
use tempfile::TempDir;

use crate::LockFile;
use crate::lock_file::{OpenMode, held_as_none};
use crate::test_support::{GrantedFlock, RacingFlock, ScriptedFlock, inode, mode};

const PRIVATE_FILE_MODE: u32 = 0o600;

fn lock_path(dir: &TempDir) -> PathBuf {
	dir.path().join("work.lock")
}

#[test]
fn lock_file_retries_after_unlink_race() {
	let dir = tempfile::tempdir().unwrap();
	let path = lock_path(&dir);
	fs::write(&path, b"").unwrap();
	let first_inode = inode(&path);
	let racing = RacingFlock::new(&path);
	let lock = LockFile::taken(
		&path,
		OpenMode::Create,
		FlockOperation::LockExclusive,
		&racing,
	)
	.unwrap();
	assert!(racing.raced());
	assert_ne!(inode(&path), first_inode);
	assert!(LockFile::try_exclusive(&path).unwrap().is_none());
	drop(lock);
	assert!(LockFile::try_exclusive(&path).unwrap().is_some());
}

#[test]
fn remove_if_free_keeps_a_held_lock() {
	let dir = tempfile::tempdir().unwrap();
	let path = lock_path(&dir);
	let exclusive = LockFile::exclusive(&path).unwrap();
	assert!(!LockFile::remove_if_free(&path).unwrap());
	assert!(path.exists());
	drop(exclusive);
	let shared = LockFile::shared(&path).unwrap();
	assert!(!LockFile::remove_if_free(&path).unwrap());
	assert!(path.exists());
	drop(shared);
	assert!(LockFile::remove_if_free(&path).unwrap());
	assert!(!path.exists());
	assert!(!LockFile::remove_if_free(&path).unwrap());
}

#[test]
fn only_would_block_means_held() {
	let dir = tempfile::tempdir().unwrap();
	let path = lock_path(&dir);
	let would_block = ScriptedFlock {
		errno: Errno::WOULDBLOCK,
	};
	let held = LockFile::taken(
		&path,
		OpenMode::Create,
		FlockOperation::NonBlockingLockExclusive,
		&would_block,
	);
	assert!(held_as_none(held).unwrap().is_none());
	assert!(!LockFile::remove_if_free_with(&path, &would_block).unwrap());
	assert!(path.exists());
	let no_lock = ScriptedFlock {
		errno: Errno::NOLCK,
	};
	let failed = LockFile::taken(
		&path,
		OpenMode::Create,
		FlockOperation::NonBlockingLockExclusive,
		&no_lock,
	);
	let held_error = held_as_none(failed).unwrap_err();
	assert_eq!(held_error.raw_os_error(), Some(Errno::NOLCK.raw_os_error()));
	let remove_error = LockFile::remove_if_free_with(&path, &no_lock).unwrap_err();
	assert_eq!(
		remove_error.raw_os_error(),
		Some(Errno::NOLCK.raw_os_error())
	);
	assert!(path.exists());
}

#[test]
fn shared_lock_coexists_with_another_and_excludes_an_exclusive_one() {
	let dir = tempfile::tempdir().unwrap();
	let path = lock_path(&dir);
	let first = LockFile::try_shared(&path).unwrap().unwrap();
	let second = LockFile::try_shared(&path).unwrap().unwrap();
	assert!(LockFile::try_exclusive(&path).unwrap().is_none());
	drop((first, second));
	let exclusive = LockFile::try_exclusive(&path).unwrap().unwrap();
	assert!(LockFile::try_shared(&path).unwrap().is_none());
	drop(exclusive);
}

#[test]
fn lock_file_is_private_and_never_follows_a_symlink() {
	let dir = tempfile::tempdir().unwrap();
	let path = lock_path(&dir);
	drop(LockFile::exclusive(&path).unwrap());
	assert_eq!(mode(&path), PRIVATE_FILE_MODE);
	let link = dir.path().join("link.lock");
	symlink(&path, &link).unwrap();
	drop(LockFile::try_exclusive(&link).unwrap_err());
	drop(LockFile::remove_if_free(&link).unwrap_err());
	let missing_dir = dir.path().join("missing").join("work.lock");
	let error = LockFile::exclusive(&missing_dir).unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::NotFound);
}

#[test]
fn only_would_block_means_another_holds_it() {
	let dir = tempfile::tempdir().unwrap();
	let path = lock_path(&dir);
	assert!(!LockFile::is_held(&path).unwrap());
	assert!(!path.exists());
	fs::write(&path, b"").unwrap();
	assert!(!LockFile::is_held(&path).unwrap());
	assert!(
		LockFile::is_held_with(
			&path,
			&ScriptedFlock {
				errno: Errno::WOULDBLOCK
			}
		)
		.unwrap()
	);
	let error = LockFile::is_held_with(
		&path,
		&ScriptedFlock {
			errno: Errno::NOLCK,
		},
	)
	.unwrap_err();
	assert_eq!(error.raw_os_error(), Some(Errno::NOLCK.raw_os_error()));
	let exclusive = LockFile::exclusive(&path).unwrap();
	assert!(LockFile::is_held(&path).unwrap());
	drop(exclusive);
	let shared = LockFile::shared(&path).unwrap();
	assert!(!LockFile::is_held(&path).unwrap());
	drop(shared);
}

#[test]
fn free_text_is_read_only_while_no_one_holds_the_lock() {
	let dir = tempfile::tempdir().unwrap();
	let path = lock_path(&dir);
	assert_eq!(LockFile::free_text(&path).unwrap(), None);
	fs::write(&path, "owner\n").unwrap();
	assert_eq!(
		LockFile::free_text(&path).unwrap().as_deref(),
		Some("owner\n")
	);
	let held = LockFile::exclusive(&path).unwrap();
	assert_eq!(LockFile::free_text(&path).unwrap(), None);
	drop(held);
	fs::remove_file(&path).unwrap();
	fs::create_dir_all(&path).unwrap();
	assert_eq!(
		LockFile::free_text(&path).unwrap_err().kind(),
		io::ErrorKind::IsADirectory
	);
}

#[test]
fn rewrite_replaces_the_whole_content() {
	let dir = tempfile::tempdir().unwrap();
	let path = lock_path(&dir);
	let lock = LockFile::exclusive(&path).unwrap();
	lock.rewrite(b"first content").unwrap();
	assert_eq!(fs::read_to_string(&path).unwrap(), "first content");
	lock.rewrite(b"second").unwrap();
	assert_eq!(fs::read_to_string(&path).unwrap(), "second");
}

#[test]
fn rewrite_fails_on_a_char_device_that_cannot_be_truncated() {
	let lock = LockFile::taken(
		Path::new("/dev/null"),
		OpenMode::Existing,
		FlockOperation::NonBlockingLockExclusive,
		&GrantedFlock,
	)
	.unwrap();
	let error = lock.rewrite(b"x").unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}
