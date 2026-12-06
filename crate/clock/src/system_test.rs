use std::task::{Context, Waker};
use std::time::Duration;

use tokio::time::advance;

use crate::{Clock as _, SystemClock};

#[test]
fn system_clock_elapsed_is_monotonic() {
	let clock = SystemClock::start();
	let first = clock.elapsed();
	let second = clock.elapsed();
	assert!(second >= first);
}

#[test]
fn system_clock_now_is_after_epoch() {
	assert!(SystemClock::start().now() > jiff::Timestamp::UNIX_EPOCH);
}

#[tokio::test(start_paused = true)]
async fn system_clock_follows_paused_time() {
	let origin = jiff::Timestamp::UNIX_EPOCH + Duration::from_secs(10);
	let clock = SystemClock::at(origin);
	clock.sleep(Duration::from_millis(1500)).await;
	assert_eq!(clock.elapsed(), Duration::from_millis(1500));
	assert_eq!(clock.now(), origin + Duration::from_millis(1500));
}

#[tokio::test(start_paused = true)]
async fn system_clock_sleeps_until_an_elapsed_deadline() {
	let clock = SystemClock::at(jiff::Timestamp::UNIX_EPOCH);
	clock.sleep(Duration::from_millis(300)).await;
	clock.sleep_until(Duration::from_secs(1)).await;
	assert_eq!(clock.elapsed(), Duration::from_secs(1));
	clock.sleep_until(Duration::from_millis(500)).await;
	assert_eq!(clock.elapsed(), Duration::from_secs(1));
}

#[tokio::test(start_paused = true)]
async fn detached_system_clock_reads_the_same_time() {
	let clock = SystemClock::at(jiff::Timestamp::UNIX_EPOCH);
	let detached = clock.detached();
	clock.sleep(Duration::from_millis(700)).await;
	assert_eq!(detached.now(), clock.now());
	assert_eq!(detached.elapsed(), Duration::from_millis(700));
}

#[tokio::test(start_paused = true)]
async fn system_clock_never_wakes_for_an_overflowing_deadline() {
	let clock = SystemClock::at(jiff::Timestamp::UNIX_EPOCH);
	let mut sleep = clock.sleep_until(Duration::MAX);
	let mut context = Context::from_waker(Waker::noop());
	assert!(sleep.as_mut().poll(&mut context).is_pending());
	advance(Duration::from_secs(u64::from(u32::MAX))).await;
	assert!(sleep.as_mut().poll(&mut context).is_pending());
}
