use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use futures::FutureExt as _;
use lockfile::LockFile;
use tempfile::TempDir;
use tokio::time::advance;

use crate::{Budget as _, MachineBudget};

fn slot_path(root: &TempDir, slot: u32) -> PathBuf {
	root.path().join("budget").join(format!("slot-{slot}.lock"))
}

fn slot_is_held(root: &TempDir, slot: u32) -> bool {
	LockFile::try_exclusive(&slot_path(root, slot))
		.unwrap()
		.is_none()
}

fn free_slot_count(root: &TempDir, slot_count: u32) -> usize {
	(0..slot_count)
		.filter(|slot| !slot_is_held(root, *slot))
		.count()
}

#[tokio::test(start_paused = true)]
async fn weight_waits_for_free_slot() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 2);
	let first = budget.acquire(2).await.unwrap();
	let mut waiting = budget.acquire(1);
	assert!((&mut waiting).now_or_never().is_none());
	drop(first);
	let second = waiting.await.unwrap();
	assert_eq!(free_slot_count(&root, 2), 1);
	drop(second);
}

#[tokio::test(start_paused = true)]
async fn waiting_weight_holds_no_slot() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 3);
	let first = budget.acquire(2).await.unwrap();
	let mut waiting = budget.acquire(2);
	assert!((&mut waiting).now_or_never().is_none());
	assert_eq!(free_slot_count(&root, 3), 1);
	drop(first);
}

#[tokio::test(start_paused = true)]
async fn grant_drop_frees_slot() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 1);
	let grant = budget.acquire(1).await.unwrap();
	assert!(slot_is_held(&root, 0));
	drop(grant);
	assert!(!slot_is_held(&root, 0));
}

#[tokio::test(start_paused = true)]
async fn weight_above_slot_count_is_capped() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 2);
	let grant = budget.acquire(5).await.unwrap();
	assert_eq!(free_slot_count(&root, 2), 0);
	drop(grant);
}

#[tokio::test(start_paused = true)]
async fn two_budget_handles_share_slot_count() {
	let root = tempfile::tempdir().unwrap();
	let first_handle = MachineBudget::open(root.path(), 2);
	let second_handle = MachineBudget::open(root.path(), 2);
	let first = first_handle.acquire(1).await.unwrap();
	let second = second_handle.acquire(1).await.unwrap();
	assert!(second_handle.acquire(1).now_or_never().is_none());
	assert!(first_handle.acquire(1).now_or_never().is_none());
	drop((first, second));
}

#[tokio::test(start_paused = true)]
async fn dead_holder_slot_is_free() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 1);
	fs::create_dir_all(root.path().join("budget")).unwrap();
	let dead = LockFile::try_exclusive(&slot_path(&root, 0))
		.unwrap()
		.unwrap();
	assert!(budget.acquire(1).now_or_never().is_none());
	drop(dead);
	let grant = budget.acquire(1).now_or_never().unwrap().unwrap();
	assert!(slot_is_held(&root, 0));
	drop(grant);
}

#[tokio::test(start_paused = true)]
async fn unusable_lease_root_is_an_error() {
	let root = tempfile::tempdir().unwrap();
	let file = root.path().join("not-a-dir");
	fs::write(&file, b"").unwrap();
	let budget = MachineBudget::open(&file, 1);
	drop(budget.acquire(1).await.unwrap_err());
}

#[tokio::test(start_paused = true)]
async fn waiter_keeps_retrying_until_release() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 1);
	let held = budget.acquire(1).await.unwrap();
	let mut waiting = budget.acquire(1);
	assert!((&mut waiting).now_or_never().is_none());
	SystemClock::start().sleep(Duration::from_secs(5)).await;
	assert!((&mut waiting).now_or_never().is_none());
	drop(held);
	drop(waiting.await.unwrap());
}

#[tokio::test(start_paused = true)]
async fn unopenable_slot_is_an_error() {
	let root = tempfile::tempdir().unwrap();
	fs::create_dir_all(slot_path(&root, 0)).unwrap();
	let budget = MachineBudget::open(root.path(), 1);
	drop(budget.acquire(1).await.unwrap_err());
}

#[tokio::test(start_paused = true)]
async fn zero_slot_count_is_one_slot() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 0);
	let grant = budget.acquire(1).await.unwrap();
	assert!(slot_is_held(&root, 0));
	assert!(budget.acquire(1).now_or_never().is_none());
	drop(grant);
}

#[tokio::test(start_paused = true)]
async fn fixed_acquire_reports_its_weight() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 4);
	let grant = budget.acquire(3).await.unwrap();
	assert_eq!(grant.held(), 3);
}

#[tokio::test(start_paused = true)]
async fn at_least_takes_every_free_slot_beyond_the_minimum() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 6);
	let other = budget.acquire(1).await.unwrap();
	let grant = budget.acquire_at_least(2, &|| 1).await.unwrap();
	assert_eq!(grant.held(), 5);
	assert_eq!(free_slot_count(&root, 6), 0);
	drop((other, grant));
	assert_eq!(free_slot_count(&root, 6), 6);
}

#[tokio::test(start_paused = true)]
async fn at_least_waits_for_its_minimum_and_holds_nothing_meanwhile() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 3);
	let first = budget.acquire(2).await.unwrap();
	let mut waiting = budget.acquire_at_least(2, &|| 1);
	assert!((&mut waiting).now_or_never().is_none());
	assert_eq!(free_slot_count(&root, 3), 1);
	drop(first);
	assert_eq!(waiting.await.unwrap().held(), 3);
}

#[tokio::test(start_paused = true)]
async fn at_least_more_than_the_slot_count_takes_them_all() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 2);
	assert_eq!(budget.acquire_at_least(5, &|| 1).await.unwrap().held(), 2);
}

#[tokio::test(start_paused = true)]
async fn at_least_leaves_a_fair_share_to_the_other_waiting_tasks() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 8);
	assert_eq!(budget.acquire_at_least(2, &|| 4).await.unwrap().held(), 2);
	assert_eq!(budget.acquire_at_least(2, &|| 2).await.unwrap().held(), 4);
}

#[tokio::test(start_paused = true)]
async fn fair_share_never_goes_under_the_minimum() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 8);
	assert_eq!(budget.acquire_at_least(3, &|| 8).await.unwrap().held(), 3);
}

#[tokio::test(start_paused = true)]
async fn share_of_zero_counts_as_alone() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 4);
	assert_eq!(budget.acquire_at_least(1, &|| 0).await.unwrap().held(), 4);
}

#[test]
fn debug_shows_slot_count_and_slot_dir() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 3);
	let shown = format!("{budget:?}");
	assert!(shown.contains("slot_count: 3"));
	let slot_dir = format!("{:?}", root.path().join("budget"));
	assert!(shown.contains(&slot_dir));
}

#[tokio::test(start_paused = true)]
async fn same_process_release_wakes_a_waiter_without_the_clock_moving() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 1);
	let held = budget.acquire(1).await.unwrap();
	let mut waiting = budget.acquire(1);
	assert!((&mut waiting).now_or_never().is_none());
	drop(held);
	let grant = waiting.now_or_never().unwrap().unwrap();
	assert!(slot_is_held(&root, 0));
	drop(grant);
}

#[tokio::test(start_paused = true)]
async fn waiter_woken_by_an_unrelated_release_keeps_waiting() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 2);
	let first = budget.acquire(1).await.unwrap();
	let second = budget.acquire(1).await.unwrap();
	let mut waiting = budget.acquire(2);
	assert!((&mut waiting).now_or_never().is_none());
	drop(first);
	assert!((&mut waiting).now_or_never().is_none());
	drop(second);
	assert_eq!(waiting.now_or_never().unwrap().unwrap().held(), 2);
}

#[tokio::test(start_paused = true)]
async fn unrelated_same_process_wakes_leave_the_backoff_where_it_was() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 2);
	fs::create_dir_all(root.path().join("budget")).unwrap();
	let other_process = LockFile::try_exclusive(&slot_path(&root, 0))
		.unwrap()
		.unwrap();
	let mut waiting = budget.acquire(2);
	assert!((&mut waiting).now_or_never().is_none());
	for _ in 0_u8..4 {
		drop(budget.acquire(1).await.unwrap());
		assert!((&mut waiting).now_or_never().is_none());
	}
	drop(other_process);
	advance(Duration::from_millis(10)).await;
	assert!((&mut waiting).now_or_never().is_some());
}

#[tokio::test(start_paused = true)]
async fn grant_holding_no_slot_wakes_nobody() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 1);
	fs::create_dir_all(root.path().join("budget")).unwrap();
	let other_process = LockFile::try_exclusive(&slot_path(&root, 0))
		.unwrap()
		.unwrap();
	let mut waiting = budget.acquire(1);
	assert!((&mut waiting).now_or_never().is_none());
	drop(other_process);
	drop(budget.acquire(0).await.unwrap());
	assert!((&mut waiting).now_or_never().is_none());
}
