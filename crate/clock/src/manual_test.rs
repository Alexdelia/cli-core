use std::task::{Context, Waker};
use std::time::Duration;

use crate::{Clock as _, ManualClock};

#[test]
fn manual_clock_advances_both() {
	let start = jiff::Timestamp::UNIX_EPOCH;
	let clock = ManualClock::at(start);
	clock.advance(Duration::from_millis(1500));
	assert_eq!(clock.now(), start + Duration::from_millis(1500));
	assert_eq!(clock.elapsed(), Duration::from_millis(1500));
}

#[test]
fn detached_manual_clock_follows_advance() {
	let clock = ManualClock::at(jiff::Timestamp::UNIX_EPOCH);
	let detached = clock.detached();
	clock.advance(Duration::from_millis(250));
	assert_eq!(detached.elapsed(), Duration::from_millis(250));
	assert_eq!(detached.now(), clock.now());
}

#[test]
fn manual_clock_sleep_until_waits_for_an_advance_past_the_deadline() {
	let clock = ManualClock::at(jiff::Timestamp::UNIX_EPOCH);
	let mut sleep = clock.sleep_until(Duration::from_secs(1));
	let mut context = Context::from_waker(Waker::noop());
	assert!(sleep.as_mut().poll(&mut context).is_pending());
	assert_eq!(clock.elapsed(), Duration::ZERO);
	clock.advance(Duration::from_secs(1));
	assert!(sleep.as_mut().poll(&mut context).is_ready());
}

#[tokio::test]
async fn manual_clock_sleep_advances() {
	let clock = ManualClock::at(jiff::Timestamp::UNIX_EPOCH);
	clock.sleep(Duration::from_secs(2)).await;
	assert_eq!(clock.elapsed(), Duration::from_secs(2));
}

#[test]
fn manual_clock_saturates_on_overflow() {
	let clock = ManualClock::at(jiff::Timestamp::UNIX_EPOCH);
	clock.advance(Duration::MAX);
	clock.advance(Duration::MAX);
	assert_eq!(clock.elapsed(), Duration::MAX);
	assert_eq!(clock.now(), jiff::Timestamp::MAX);
}
