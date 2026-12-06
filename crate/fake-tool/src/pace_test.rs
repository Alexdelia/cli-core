use std::time::Duration;

use crate::pace::{due_line, wait};

#[test]
fn pace_waits_when_ahead() {
	let due_table = [
		(Duration::ZERO, 10_000, 0),
		(Duration::from_micros(99), 10_000, 0),
		(Duration::from_micros(100), 10_000, 1),
		(Duration::from_millis(200), 10_000, 2_000),
		(Duration::from_secs(2), 100_000, 200_000),
	];
	for (elapsed, rate, due) in due_table {
		assert_eq!(due_line(elapsed, rate), due, "{elapsed:?} at {rate}/s");
	}
	let wait_table = [
		(Duration::ZERO, 1, 10_000, Duration::from_micros(100)),
		(
			Duration::from_micros(40),
			1,
			10_000,
			Duration::from_micros(60),
		),
		(Duration::from_micros(100), 1, 10_000, Duration::ZERO),
		(Duration::from_millis(5), 3, 10_000, Duration::ZERO),
		(
			Duration::from_millis(1),
			200,
			100_000,
			Duration::from_millis(1),
		),
	];
	for (elapsed, line, rate, expected) in wait_table {
		assert_eq!(
			wait(elapsed, line, rate),
			expected,
			"line {line} after {elapsed:?} at {rate}/s"
		);
	}
}
