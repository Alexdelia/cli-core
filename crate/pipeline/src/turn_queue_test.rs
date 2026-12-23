use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use futures::FutureExt as _;
use lockfile::LockFile;
use tempfile::TempDir;
use tokio::time::advance;

use crate::turn_queue::TurnQueue;

const FIRST_RETRY: Duration = Duration::from_millis(10);

fn hold(path: &Path) -> LockFile {
	LockFile::try_exclusive(path).unwrap().unwrap()
}

fn root_with_queue() -> TempDir {
	let root = tempfile::tempdir().unwrap();
	fs::create_dir_all(root.path().join("queue")).unwrap();
	root
}

fn ticket_path(root: &TempDir, number: u64) -> PathBuf {
	root.path().join("queue").join(format!("{number}.lock"))
}

#[tokio::test(start_paused = true)]
async fn turn_waits_for_the_older_ticket_of_another_process() {
	let root = root_with_queue();
	let older = hold(&ticket_path(&root, 4));
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	let mut waiting = queue.take_turn();
	assert!((&mut waiting).now_or_never().is_none());
	assert!(ticket_path(&root, 5).exists());
	assert!(LockFile::is_held(&ticket_path(&root, 5)).unwrap());
	assert!(!LockFile::is_held(&root.path().join("turn.lock")).unwrap());
	drop(older);
	advance(FIRST_RETRY).await;
	let turn = waiting.now_or_never().unwrap().unwrap();
	assert!(LockFile::is_held(&root.path().join("turn.lock")).unwrap());
	drop(turn);
}

#[tokio::test(start_paused = true)]
async fn turn_leaves_no_ticket_behind() {
	let root = root_with_queue();
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	drop(queue.take_turn().await.unwrap());
	assert_eq!(fs::read_dir(root.path().join("queue")).unwrap().count(), 0);
}

#[tokio::test(start_paused = true)]
async fn ticket_of_a_dead_process_is_removed() {
	let root = root_with_queue();
	drop(hold(&ticket_path(&root, 0)));
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	drop(queue.take_turn().now_or_never().unwrap().unwrap());
	assert!(!ticket_path(&root, 0).exists());
}

#[tokio::test(start_paused = true)]
async fn file_that_is_no_ticket_is_ignored() {
	let root = root_with_queue();
	let queue_dir = root.path().join("queue");
	let other_list = [
		hold(&queue_dir.join("0.txt")),
		hold(&queue_dir.join("a.lock")),
	];
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	assert!(queue.take_turn().now_or_never().is_some());
	drop(other_list);
}

#[tokio::test(start_paused = true)]
async fn dropped_waiter_does_not_let_the_next_one_pass_the_first() {
	let root = root_with_queue();
	let first = hold(&ticket_path(&root, 0));
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	let mut second = queue.take_turn();
	let mut third = queue.take_turn();
	assert!((&mut second).now_or_never().is_none());
	assert!((&mut third).now_or_never().is_none());
	drop(second);
	assert!((&mut third).now_or_never().is_none());
	drop(first);
	advance(FIRST_RETRY).await;
	assert!(third.now_or_never().is_some());
}

#[tokio::test(start_paused = true)]
async fn retry_starts_short_again_once_the_front_moved() {
	let root = root_with_queue();
	let first = hold(&ticket_path(&root, 0));
	let second = hold(&ticket_path(&root, 1));
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	let mut waiting = queue.take_turn();
	for _ in 0_u8..10 {
		assert!((&mut waiting).now_or_never().is_none());
		advance(Duration::from_millis(500)).await;
	}
	drop(first);
	assert!((&mut waiting).now_or_never().is_none());
	drop(second);
	advance(FIRST_RETRY).await;
	assert!(waiting.now_or_never().is_some());
}

#[tokio::test(start_paused = true)]
async fn joining_waits_for_another_process_that_joins() {
	let root = root_with_queue();
	let joining = hold(&root.path().join("queue.lock"));
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	let mut waiting = queue.take_turn();
	assert!((&mut waiting).now_or_never().is_none());
	drop(joining);
	clock.sleep(FIRST_RETRY).await;
	assert!(waiting.now_or_never().is_some());
}

#[tokio::test(start_paused = true)]
async fn unopenable_join_file_is_an_error() {
	let root = root_with_queue();
	fs::create_dir_all(root.path().join("queue.lock")).unwrap();
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	drop(queue.take_turn().await.unwrap_err());
}

#[tokio::test(start_paused = true)]
async fn missing_queue_directory_is_an_error_when_joining() {
	let root = root_with_queue();
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	fs::remove_dir(root.path().join("queue")).unwrap();
	drop(queue.take_turn().await.unwrap_err());
}

#[tokio::test(start_paused = true)]
async fn missing_queue_directory_is_an_error_when_waiting() {
	let root = root_with_queue();
	let older = hold(&ticket_path(&root, 0));
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	let mut waiting = queue.take_turn();
	assert!((&mut waiting).now_or_never().is_none());
	fs::remove_dir_all(root.path().join("queue")).unwrap();
	drop(older);
	drop(waiting.await.unwrap_err());
}

#[tokio::test(start_paused = true)]
async fn unopenable_older_ticket_is_an_error() {
	let root = root_with_queue();
	fs::create_dir_all(ticket_path(&root, 0)).unwrap();
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	drop(queue.take_turn().await.unwrap_err());
}

#[tokio::test(start_paused = true)]
async fn older_ticket_that_becomes_unopenable_is_an_error() {
	let root = root_with_queue();
	let older = hold(&ticket_path(&root, 0));
	let clock = SystemClock::start();
	let queue = TurnQueue::open(root.path(), &clock).unwrap();
	let mut waiting = queue.take_turn();
	assert!((&mut waiting).now_or_never().is_none());
	fs::remove_file(ticket_path(&root, 0)).unwrap();
	fs::create_dir_all(ticket_path(&root, 0)).unwrap();
	drop(older);
	drop(waiting.await.unwrap_err());
}
