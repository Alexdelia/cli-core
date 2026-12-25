use proptest::prelude::*;

use super::entry_codec::{decoded, encoded};
use crate::test_support::fixed_seed;

proptest! {
	#![proptest_config(fixed_seed())]

	#[test]
	fn entry_list_round_trips(
		entry_list in prop::collection::vec(prop::collection::vec(any::<u8>(), 0..8), 0..5)
	) {
		prop_assert_eq!(decoded(&encoded(&entry_list)), Some(entry_list));
	}
}

#[test]
fn malformed_content_is_refused() {
	let entry_past_the_end = [9, 0, 0, 0, 0, 0, 0, 0, 1];
	let endless_entry = [0xFF; 8];
	let partial_length = [1, 0, 0];
	for content in [
		entry_past_the_end.as_slice(),
		&endless_entry,
		&partial_length,
	] {
		assert_eq!(decoded(content), None);
	}
}
