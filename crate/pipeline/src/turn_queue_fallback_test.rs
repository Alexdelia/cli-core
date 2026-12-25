use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use clock::SystemClock;
use futures::FutureExt as _;
use lockfile::LockFile;
use tempfile::TempDir;

use crate::turn_queue::TurnQueue;

fn assert_turn_is_exclusive(root: &Path) {
	let clock = SystemClock::start();
	let queue = TurnQueue::new(root, &clock);
	let turn = queue.take_turn().now_or_never().unwrap().unwrap();
	let mut waiting = queue.take_turn();
	assert!((&mut waiting).now_or_never().is_none());
	drop(turn);
	drop(waiting.now_or_never().unwrap().unwrap());
}

fn root_with_queue() -> (TempDir, PathBuf) {
	let root = tempfile::tempdir().unwrap();
	let queue_dir = root.path().join("queue");
	fs::create_dir_all(&queue_dir).unwrap();
	(root, queue_dir)
}

#[tokio::test(start_paused = true)]
async fn read_only_queue_leaves_the_turn_alone() {
	let (root, queue_dir) = root_with_queue();
	fs::set_permissions(&queue_dir, Permissions::from_mode(0o555)).unwrap();
	assert_turn_is_exclusive(root.path());
}

#[tokio::test(start_paused = true)]
async fn queue_that_is_no_directory_leaves_the_turn_alone() {
	let root = tempfile::tempdir().unwrap();
	fs::write(root.path().join("queue"), b"").unwrap();
	assert_turn_is_exclusive(root.path());
}

#[tokio::test(start_paused = true)]
async fn unopenable_join_file_leaves_the_turn_alone() {
	let (root, _) = root_with_queue();
	fs::create_dir_all(root.path().join("queue.lock")).unwrap();
	assert_turn_is_exclusive(root.path());
}

#[tokio::test(start_paused = true)]
async fn unopenable_older_ticket_leaves_the_turn_alone() {
	let (root, queue_dir) = root_with_queue();
	fs::create_dir_all(queue_dir.join("0.lock")).unwrap();
	assert_turn_is_exclusive(root.path());
}

#[tokio::test(start_paused = true)]
async fn queue_removed_while_joining_leaves_the_turn_alone() {
	let (root, queue_dir) = root_with_queue();
	let joining = LockFile::try_exclusive(&root.path().join("queue.lock"))
		.unwrap()
		.unwrap();
	let clock = SystemClock::start();
	let queue = TurnQueue::new(root.path(), &clock);
	let mut waiting = queue.take_turn();
	assert!((&mut waiting).now_or_never().is_none());
	fs::remove_dir(&queue_dir).unwrap();
	drop(joining);
	drop(waiting.await.unwrap());
}

#[tokio::test(start_paused = true)]
async fn queue_removed_while_waiting_leaves_the_turn_alone() {
	let (root, queue_dir) = root_with_queue();
	let older = LockFile::try_exclusive(&queue_dir.join("0.lock"))
		.unwrap()
		.unwrap();
	let clock = SystemClock::start();
	let queue = TurnQueue::new(root.path(), &clock);
	let mut waiting = queue.take_turn();
	assert!((&mut waiting).now_or_never().is_none());
	fs::remove_dir_all(&queue_dir).unwrap();
	drop(older);
	drop(waiting.await.unwrap());
}

#[tokio::test(start_paused = true)]
async fn older_ticket_that_becomes_unopenable_leaves_the_turn_alone() {
	let (root, queue_dir) = root_with_queue();
	let ticket_path = queue_dir.join("0.lock");
	let older = LockFile::try_exclusive(&ticket_path).unwrap().unwrap();
	let clock = SystemClock::start();
	let queue = TurnQueue::new(root.path(), &clock);
	let mut waiting = queue.take_turn();
	assert!((&mut waiting).now_or_never().is_none());
	fs::remove_file(&ticket_path).unwrap();
	fs::create_dir_all(&ticket_path).unwrap();
	drop(older);
	drop(waiting.await.unwrap());
}
