use std::fs;
use std::ops::Range;

use crate::test_support::{ScratchStore, sample_key};
use crate::{Key, LEDGER_LIMIT};

fn numbered(number: usize) -> Key {
	Key::from_byte_array(u128::try_from(number).unwrap().to_be_bytes())
}

fn numbered_list(range: Range<usize>) -> Vec<Key> {
	range.map(numbered).collect()
}

fn write_ledger(scratch: &ScratchStore, work: &Key, key_list: &[Key]) {
	let byte_list: Vec<u8> = key_list
		.iter()
		.flat_map(|key| key.to_byte_array())
		.collect();
	fs::write(scratch.foreign("ledger", work), byte_list).unwrap();
}

#[test]
fn full_ledger_keeps_the_newest_half_once_over_the_limit() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	write_ledger(&scratch, &work, &numbered_list(1..LEDGER_LIMIT));
	let mut ledger = scratch.store.ledger(&work).unwrap();
	ledger.add(&[numbered(LEDGER_LIMIT)]).unwrap();
	assert_eq!(scratch.store.ledger(&work).unwrap().len(), LEDGER_LIMIT);

	ledger.add(&[numbered(LEDGER_LIMIT + 1)]).unwrap();
	assert_eq!(ledger.len(), LEDGER_LIMIT + 1);
	let compacted = scratch.store.ledger(&work).unwrap();
	assert_eq!(compacted.len(), LEDGER_LIMIT.div_euclid(2));
	let kept_from = LEDGER_LIMIT.div_euclid(2) + 2;
	assert!(!compacted.contains(&numbered(kept_from - 1)));
	assert!(
		(kept_from..=LEDGER_LIMIT + 1)
			.map(numbered)
			.all(|key| compacted.contains(&key))
	);
}

#[test]
fn record_repeated_by_concurrent_writers_counts_once_when_compacted() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let repeated_list: Vec<Key> = numbered_list(0..LEDGER_LIMIT.div_euclid(2))
		.into_iter()
		.flat_map(|key| [key, key])
		.collect();
	write_ledger(&scratch, &work, &repeated_list);
	let mut ledger = scratch.store.ledger(&work).unwrap();
	ledger.add(&[numbered(LEDGER_LIMIT)]).unwrap();
	let compacted = scratch.store.ledger(&work).unwrap();
	assert_eq!(compacted.len(), LEDGER_LIMIT.div_euclid(2));
	assert!(compacted.contains(&numbered(LEDGER_LIMIT)));
	assert!(compacted.contains(&numbered(1)));
	assert!(!compacted.contains(&numbered(0)));
}
