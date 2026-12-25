use std::cell::Cell;
use std::fs;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use futures::FutureExt as _;
use futures::future::{LocalBoxFuture, join, join_all};
use lockfile::LockFile;
use tokio::time::advance;

use crate::test_support::{free_slot_count, slot_is_held, slot_path, turn_is_held, turn_path};
use crate::{Budget as _, MachineBudget};

fn count_light_grant_during_heavy_wait(light_count: u8) -> LocalBoxFuture<'static, u32> {
	Box::pin(async move {
		let root = tempfile::tempdir().unwrap();
		let clock = SystemClock::start();
		let light_process = MachineBudget::open(root.path(), 4);
		let heavy_process = MachineBudget::open(root.path(), 4);
		let grant_count = Cell::new(0);
		let light_list = join_all((0..light_count).map(|index| {
			let hold =
				Duration::from_millis(u64::from(index).saturating_mul(20).saturating_add(150));
			take_light_slot_again_and_again(&light_process, &clock, hold, &grant_count)
		}));
		let heavy = async {
			clock.sleep(Duration::from_secs(1)).await;
			let count_before: u32 = grant_count.get();
			let grant = heavy_process.acquire(4).await.unwrap();
			assert_eq!(grant.held(), 4);
			grant_count.get().saturating_sub(count_before)
		};
		join(heavy, light_list).await.0
	})
}

fn take_light_slot_again_and_again<'test>(
	budget: &'test MachineBudget,
	clock: &'test SystemClock,
	hold: Duration,
	grant_count: &'test Cell<u32>,
) -> LocalBoxFuture<'test, ()> {
	Box::pin(async move {
		for _ in 0_u8..50 {
			let grant = budget.acquire(1).await.unwrap();
			grant_count.set(grant_count.get().saturating_add(1));
			clock.sleep(hold).await;
			drop(grant);
		}
	})
}

#[tokio::test(start_paused = true)]
async fn light_tasks_that_come_back_at_once_never_overtake_a_heavy_waiter() {
	assert_eq!(count_light_grant_during_heavy_wait(3).await, 0);
}

#[tokio::test(start_paused = true)]
async fn heavy_waiter_lets_only_the_light_ones_already_waiting_pass() {
	assert_eq!(count_light_grant_during_heavy_wait(5).await, 1);
	assert_eq!(count_light_grant_during_heavy_wait(7).await, 3);
}

#[tokio::test(start_paused = true)]
async fn heavy_waiters_are_served_in_the_order_they_came() {
	let root = tempfile::tempdir().unwrap();
	let first_process = MachineBudget::open(root.path(), 4);
	let second_process = MachineBudget::open(root.path(), 4);
	let light = first_process.acquire(1).await.unwrap();
	let mut first = first_process.acquire(4);
	let mut second = second_process.acquire(3);
	assert!((&mut first).now_or_never().is_none());
	assert!((&mut second).now_or_never().is_none());
	drop(light);
	assert!((&mut second).now_or_never().is_none());
	let first_grant = first.now_or_never().unwrap().unwrap();
	assert!((&mut second).now_or_never().is_none());
	drop(first_grant);
	assert_eq!(second.now_or_never().unwrap().unwrap().held(), 3);
}

#[tokio::test(start_paused = true)]
async fn light_acquire_waits_for_the_turn_although_a_slot_is_released() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 3);
	let first = budget.acquire(1).await.unwrap();
	let second = budget.acquire(1).await.unwrap();
	let mut heavy = budget.acquire(3);
	assert!((&mut heavy).now_or_never().is_none());
	drop(first);
	assert!(budget.acquire(1).now_or_never().is_none());
	drop(second);
	assert_eq!(heavy.now_or_never().unwrap().unwrap().held(), 3);
}

#[tokio::test(start_paused = true)]
async fn dropped_waiter_gives_back_its_turn_and_its_slots() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 3);
	let held = budget.acquire(1).await.unwrap();
	let mut waiting = budget.acquire(3);
	assert!((&mut waiting).now_or_never().is_none());
	assert!(turn_is_held(&root));
	assert_eq!(free_slot_count(&root, 3), 0);
	drop(waiting);
	assert!(!turn_is_held(&root));
	assert_eq!(free_slot_count(&root, 3), 2);
	drop(held);
}

#[tokio::test(start_paused = true)]
async fn dropped_waiter_wakes_the_next_one_without_the_clock_moving() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 2);
	let held = budget.acquire(1).await.unwrap();
	let mut heavy = budget.acquire(2);
	let mut light = budget.acquire(1);
	assert!((&mut heavy).now_or_never().is_none());
	assert!((&mut light).now_or_never().is_none());
	drop(heavy);
	assert_eq!(light.now_or_never().unwrap().unwrap().held(), 1);
	drop(held);
}

#[tokio::test(start_paused = true)]
async fn complete_grant_leaves_the_turn_free() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 2);
	let grant = budget.acquire(1).await.unwrap();
	assert!(!turn_is_held(&root));
	drop(grant);
}

#[tokio::test(start_paused = true)]
async fn turn_of_a_dead_process_is_free() {
	let root = tempfile::tempdir().unwrap();
	fs::create_dir_all(root.path().join("budget")).unwrap();
	let dead = LockFile::try_exclusive(&turn_path(&root)).unwrap().unwrap();
	let budget = MachineBudget::open(root.path(), 1);
	let mut waiting = budget.acquire(1);
	assert!((&mut waiting).now_or_never().is_none());
	assert!(!slot_is_held(&root, 0));
	drop(dead);
	advance(Duration::from_millis(10)).await;
	assert_eq!(waiting.now_or_never().unwrap().unwrap().held(), 1);
}

#[tokio::test(start_paused = true)]
async fn holder_without_a_turn_only_delays_the_waiter() {
	let root = tempfile::tempdir().unwrap();
	fs::create_dir_all(root.path().join("budget")).unwrap();
	let older_version = LockFile::try_exclusive(&slot_path(&root, 1))
		.unwrap()
		.unwrap();
	let budget = MachineBudget::open(root.path(), 2);
	let mut waiting = budget.acquire(2);
	assert!((&mut waiting).now_or_never().is_none());
	assert!(slot_is_held(&root, 0));
	drop(older_version);
	advance(Duration::from_millis(10)).await;
	assert_eq!(waiting.now_or_never().unwrap().unwrap().held(), 2);
}

#[tokio::test(start_paused = true)]
async fn count_of_zero_needs_no_turn_and_no_slot() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 3);
	assert_eq!(budget.acquire_at_least(0, &|| 1).await.unwrap().held(), 0);
	let slot_dir = root.path().join("budget");
	assert_eq!(fs::read_dir(slot_dir).unwrap().count(), 0);
	let held = budget.acquire(1).await.unwrap();
	let mut waiting = budget.acquire(3);
	assert!((&mut waiting).now_or_never().is_none());
	assert_eq!(budget.acquire(0).await.unwrap().held(), 0);
	assert_eq!(budget.acquire_at_least(0, &|| 1).await.unwrap().held(), 0);
	drop(held);
}

#[tokio::test(start_paused = true)]
async fn at_least_above_the_slot_count_waits_for_every_slot() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 2);
	let held = budget.acquire(1).await.unwrap();
	let mut waiting = budget.acquire_at_least(5, &|| 1);
	assert!((&mut waiting).now_or_never().is_none());
	drop(held);
	assert_eq!(waiting.now_or_never().unwrap().unwrap().held(), 2);
}

#[tokio::test(start_paused = true)]
async fn at_least_reads_the_share_when_its_minimum_is_met() {
	let root = tempfile::tempdir().unwrap();
	let budget = MachineBudget::open(root.path(), 8);
	let held = budget.acquire(7).await.unwrap();
	let waiting_count = Cell::new(1);
	let share = || waiting_count.get();
	let mut waiting = budget.acquire_at_least(2, &share);
	assert!((&mut waiting).now_or_never().is_none());
	waiting_count.set(2);
	drop(held);
	assert_eq!(waiting.now_or_never().unwrap().unwrap().held(), 4);
}

#[tokio::test(start_paused = true)]
async fn unopenable_turn_is_an_error() {
	let root = tempfile::tempdir().unwrap();
	fs::create_dir_all(turn_path(&root)).unwrap();
	let budget = MachineBudget::open(root.path(), 1);
	drop(budget.acquire(1).await.unwrap_err());
}

#[tokio::test(start_paused = true)]
async fn long_wait_still_sees_a_slot_of_another_process_within_a_hundred_milliseconds() {
	let root = tempfile::tempdir().unwrap();
	fs::create_dir_all(root.path().join("budget")).unwrap();
	let other_process = LockFile::try_exclusive(&slot_path(&root, 0))
		.unwrap()
		.unwrap();
	let budget = MachineBudget::open(root.path(), 1);
	let mut waiting = budget.acquire(1);
	for _ in 0_u8..10 {
		assert!((&mut waiting).now_or_never().is_none());
		advance(Duration::from_millis(500)).await;
	}
	assert!((&mut waiting).now_or_never().is_none());
	drop(other_process);
	advance(Duration::from_millis(100)).await;
	assert!(waiting.now_or_never().is_some());
}
