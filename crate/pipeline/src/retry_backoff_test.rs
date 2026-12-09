use std::iter;
use std::time::Duration;

use crate::retry_backoff::RetryBackoff;

#[test]
fn backoff_doubles_from_ten_milliseconds_to_a_half_second_cap() {
	let mut backoff = RetryBackoff::new();
	let delay_list: Vec<Duration> = iter::repeat_with(|| {
		let delay = backoff.delay();
		backoff.advance();
		delay
	})
	.take(9)
	.collect();
	let expected_millisecond = [10, 20, 40, 80, 160, 320, 500, 500, 500];
	assert_eq!(delay_list, expected_millisecond.map(Duration::from_millis));
}
