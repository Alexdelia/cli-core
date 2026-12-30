use std::collections::HashSet;
use std::fs::File;
use std::ops::Range;

use proptest::prelude::*;

use crate::Key;
use crate::test_support::{ScratchStore, fixed_seed, sample_key};

fn key_list(count: Range<usize>) -> impl Strategy<Value = Vec<Key>> {
	prop::collection::vec(any::<u128>(), count).prop_map(|number_list| {
		number_list
			.into_iter()
			.map(|number| Key::from_byte_array(number.to_be_bytes()))
			.collect()
	})
}

proptest! {
	#![proptest_config(fixed_seed())]

	#[test]
	fn truncated_ledger_keeps_its_whole_record_and_grows_again(
		first in key_list(1..12),
		second in key_list(0..6),
		cut in any::<prop::sample::Index>(),
	) {
		let scratch = ScratchStore::new().unwrap();
		let work = sample_key("lint");
		scratch.store.ledger(&work).unwrap().add(&first).unwrap();
		let file = File::options()
			.write(true)
			.open(scratch.entry("ledger", &work))
			.unwrap();
		let byte_count = file.metadata().unwrap().len();
		let kept_byte = cut.index(usize::try_from(byte_count).unwrap().saturating_add(1));
		file.set_len(u64::try_from(kept_byte).unwrap()).unwrap();

		let kept = &first[..kept_byte.div_euclid(Key::BYTE_COUNT).min(first.len())];
		let mut ledger = scratch.store.ledger(&work).unwrap();
		prop_assert_eq!(ledger.len(), kept.len());
		prop_assert!(kept.iter().all(|key| ledger.contains(key)));

		ledger.add(&second).unwrap();
		let reloaded = scratch.store.ledger(&work).unwrap();
		let expected: HashSet<Key> = kept.iter().chain(&second).copied().collect();
		prop_assert_eq!(reloaded.len(), expected.len());
		prop_assert!(expected.iter().all(|key| reloaded.contains(key)));
	}
}
