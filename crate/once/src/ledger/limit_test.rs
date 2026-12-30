use std::fs;
use std::ops::Range;

use super::capacity::Capacity;
use crate::test_support::{NOW, ScratchStore, sample_key};
use crate::{Key, LEDGER_LIMIT};
use jiff::Timestamp;

fn numbered(number: usize) -> Key {
	Key::from_byte_array(u128::try_from(number).unwrap().to_be_bytes())
}

fn numbered_list(range: Range<usize>) -> Vec<Key> {
	range.map(numbered).collect()
}

fn slowly_filled(key_list: &[Key]) -> Vec<Key> {
	[
		&[Capacity::since(Timestamp::UNIX_EPOCH).to_mark()],
		key_list,
	]
	.concat()
}

fn write_ledger(scratch: &ScratchStore, work: &Key, key_list: &[Key]) {
	let byte_list: Vec<u8> = key_list
		.iter()
		.flat_map(|key| key.to_byte_array())
		.collect();
	fs::write(scratch.foreign("ledger", work), byte_list).unwrap();
}

#[test]
fn slowly_filled_ledger_keeps_the_newest_half_once_over_the_limit() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	write_ledger(
		&scratch,
		&work,
		&slowly_filled(&numbered_list(2..LEDGER_LIMIT)),
	);
	let mut ledger = scratch.store.ledger(&work).unwrap();
	ledger.add(&[numbered(LEDGER_LIMIT)]).unwrap();
	assert_eq!(scratch.store.ledger(&work).unwrap().len(), LEDGER_LIMIT - 1);

	ledger.add(&[numbered(LEDGER_LIMIT + 1)]).unwrap();
	assert_eq!(ledger.len(), LEDGER_LIMIT);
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
	write_ledger(&scratch, &work, &slowly_filled(&repeated_list));
	let mut ledger = scratch.store.ledger(&work).unwrap();
	ledger.add(&[numbered(LEDGER_LIMIT)]).unwrap();
	let compacted = scratch.store.ledger(&work).unwrap();
	assert_eq!(compacted.len(), LEDGER_LIMIT.div_euclid(2));
	assert!(compacted.contains(&numbered(LEDGER_LIMIT)));
	assert!(compacted.contains(&numbered(1)));
	assert!(!compacted.contains(&numbered(0)));
}

#[test]
fn ledger_that_filled_up_since_its_mark_forgets_nothing() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let mut record_list = vec![Capacity::since(NOW).to_mark()];
	record_list.extend(numbered_list(0..LEDGER_LIMIT));
	write_ledger(&scratch, &work, &record_list);
	let mut ledger = scratch.store.ledger(&work).unwrap();
	assert_eq!(ledger.len(), LEDGER_LIMIT);
	ledger.add(&[numbered(LEDGER_LIMIT)]).unwrap();
	let next = scratch.store.ledger(&work).unwrap();
	assert_eq!(next.len(), LEDGER_LIMIT + 1);
	assert!(next.contains(&numbered(0)));
}
