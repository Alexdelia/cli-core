use std::time::{Duration, SystemTime};

use jiff::Timestamp;

use super::age_cutoff;

#[test]
fn cutoff_is_the_age_before_now() {
	let now = Timestamp::constant(10, 0);
	assert_eq!(
		age_cutoff(now, Duration::from_secs(3)),
		SystemTime::UNIX_EPOCH + Duration::from_secs(7)
	);
}

#[test]
fn endless_age_keeps_everything_since_the_epoch() {
	assert_eq!(
		age_cutoff(Timestamp::UNIX_EPOCH, Duration::MAX),
		SystemTime::UNIX_EPOCH
	);
}
