use std::pin::pin;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;

use super::interrupt_rule::InterruptRule;
use crate::test_support::poll_once::poll_once;

#[tokio::test(start_paused = true)]
async fn second_interrupt_within_a_two_second_window_cancels() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let mut rule = InterruptRule::default();
	assert!(!rule.cancels(b"abc", &clock));
	assert!(!rule.cancels(b"\x03", &clock));
	clock.sleep(Duration::from_secs(2)).await;
	assert!(rule.cancels(b"x\x03", &clock));
}

#[tokio::test(start_paused = true)]
async fn two_interrupts_in_one_key_cancel() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	assert!(InterruptRule::default().cancels(b"\x03\x03", &clock));
}

#[tokio::test(start_paused = true)]
async fn late_second_interrupt_starts_a_new_window() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let mut rule = InterruptRule::default();
	assert!(!rule.cancels(b"\x03", &clock));
	clock.sleep(Duration::from_millis(2001)).await;
	assert!(!rule.cancels(b"\x03", &clock));
	clock.sleep(Duration::from_secs(1)).await;
	assert!(rule.cancels(b"\x03", &clock));
}

#[tokio::test(start_paused = true)]
async fn still_alive_5s_after_the_first_interrupt_expires() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let mut rule = InterruptRule::default();
	let _first_press = rule.cancels(b"\x03", &clock);
	clock.sleep(Duration::from_secs(4)).await;
	let _second_press = rule.cancels(b"\x03", &clock);
	rule.expired().await;
	assert_eq!(clock.elapsed(), Duration::from_secs(5));
}

#[test]
fn no_interrupt_never_expires() {
	let mut rule = InterruptRule::default();
	assert_eq!(poll_once(pin!(rule.expired())), None);
}
