use std::time::Duration;

use clock::Clock as _;

use crate::test_support::FakeClock;

#[test]
fn a_fake_clock_tells_the_epoch_plus_elapsed_time() {
	let clock = FakeClock::new();
	clock.advance(Duration::from_secs(2));
	assert_eq!(
		clock.now(),
		jiff::Timestamp::UNIX_EPOCH
			.checked_add(Duration::from_secs(2))
			.expect("timestamp")
	);
}
