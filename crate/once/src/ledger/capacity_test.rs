use jiff::{SignedDuration, Timestamp};

use super::capacity::{Capacity, LARGEST_LIMIT, LEDGER_LIMIT};
use crate::Key;
use crate::test_support::{NOW, sample_key};

const MONTH: SignedDuration = SignedDuration::from_hours(720);
const SECOND: SignedDuration = SignedDuration::from_secs(1);

fn limit_once_full(now: Timestamp) -> Option<usize> {
	Capacity::since(NOW)
		.grown_for(LEDGER_LIMIT + 1, now)
		.map(Capacity::limit)
}

#[test]
fn ledger_filled_within_a_month_grows() {
	for now in [NOW, NOW + MONTH, NOW - MONTH] {
		assert_eq!(limit_once_full(now), Some(LEDGER_LIMIT * 2), "{now}");
	}
	for now in [NOW + MONTH + SECOND, NOW - MONTH - SECOND] {
		assert_eq!(limit_once_full(now), None, "{now}");
	}
}

#[test]
fn growth_holds_every_record_up_to_the_largest_limit() {
	let filled = |record_count| Capacity::since(NOW).grown_for(record_count, NOW);
	for record_count in [LEDGER_LIMIT + 1, 300_001, LARGEST_LIMIT] {
		assert!(filled(record_count).unwrap().limit() >= record_count);
	}
	for record_count in [LARGEST_LIMIT + 1, usize::MAX] {
		assert_eq!(filled(record_count), None);
	}
}

#[test]
fn settling_keeps_what_was_just_added() {
	let settled = |key_count| Capacity::since(NOW).settled_for(key_count, NOW);
	assert_eq!(settled(1), Capacity::since(NOW));
	assert!(settled(300_001).kept_count() >= 300_001);
	for key_count in [LARGEST_LIMIT, usize::MAX] {
		assert_eq!(settled(key_count).limit(), LARGEST_LIMIT);
	}
}

#[test]
fn mark_tells_the_capacity_it_was_made_of() {
	for limit in [LEDGER_LIMIT, LEDGER_LIMIT * 2, LARGEST_LIMIT] {
		let capacity = Capacity::since(NOW).grown_for(limit, NOW).unwrap();
		assert_eq!(capacity.limit(), limit);
		assert_eq!(Capacity::marked(capacity.to_mark()), Some(capacity));
	}
	let ancient = Capacity::since(Timestamp::UNIX_EPOCH - SECOND);
	assert_eq!(
		Capacity::marked(ancient.to_mark()),
		Some(Capacity::since(Timestamp::UNIX_EPOCH))
	);
}

#[test]
fn key_is_no_mark() {
	for key in [
		sample_key("lint"),
		Key::from_byte_array([0; Key::BYTE_COUNT]),
		Key::from_byte_array([0xFF; Key::BYTE_COUNT]),
	] {
		assert_eq!(Capacity::marked(key), None, "{key}");
	}
}

#[test]
fn mark_nobody_wrote_stays_within_the_limits() {
	let marked = |byte: u8| {
		let mut byte_array = [byte; Key::BYTE_COUNT];
		byte_array[..8].copy_from_slice(b"ledger\0\0");
		Capacity::marked(Key::from_byte_array(byte_array)).map(Capacity::limit)
	};
	assert_eq!(marked(0), Some(LEDGER_LIMIT));
	assert_eq!(marked(0x7F), Some(LARGEST_LIMIT));
	assert_eq!(marked(0xFF), None);
}
