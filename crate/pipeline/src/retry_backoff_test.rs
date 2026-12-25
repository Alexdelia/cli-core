use std::iter;
use std::time::Duration;

use crate::retry_backoff::RetryBackoff;

fn delay_list(mut backoff: RetryBackoff) -> Vec<Duration> {
	iter::repeat_with(|| {
		let delay = backoff.delay();
		backoff.advance();
		delay
	})
	.take(6)
	.collect()
}

#[test]
fn slot_backoff_doubles_from_ten_to_a_hundred_milliseconds() {
	let expected_millisecond = [10, 20, 40, 80, 100, 100];
	assert_eq!(
		delay_list(RetryBackoff::for_slot()),
		expected_millisecond.map(Duration::from_millis)
	);
}

#[test]
fn queue_backoff_doubles_from_two_to_twenty_milliseconds() {
	let expected_millisecond = [2, 4, 8, 16, 20, 20];
	assert_eq!(
		delay_list(RetryBackoff::for_queue()),
		expected_millisecond.map(Duration::from_millis)
	);
}
