use jiff::Timestamp;

use crate::throttle::Throttle;

fn at(millisecond: i64) -> Timestamp {
	Timestamp::from_millisecond(millisecond).unwrap()
}

#[test]
fn first_redraw_is_due() {
	assert!(Throttle::default().due(at(0)));
}

#[test]
fn redraw_due_fifty_ms_after_the_last() {
	let mut throttle = Throttle::default();
	throttle.mark(at(100));
	assert!(!throttle.due(at(100)));
	assert!(!throttle.due(at(149)));
	assert!(throttle.due(at(150)));
}

#[test]
fn backward_clock_step_is_due() {
	let mut throttle = Throttle::default();
	throttle.mark(at(100));
	assert!(throttle.due(at(99)));
	assert!(throttle.due(at(50)));
}
