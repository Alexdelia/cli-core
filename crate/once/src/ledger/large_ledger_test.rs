use std::fs;
use std::ops::Range;

use crate::test_support::{ScratchStore, sample_key};
use crate::{Key, LEDGER_LIMIT};

const BATCH: usize = LEDGER_LIMIT.div_euclid(4);
const UNIT_COUNT: usize = BATCH * 5;

fn numbered_list(range: Range<usize>) -> Vec<Key> {
	range
		.map(|number| Key::from_byte_array(u128::try_from(number).unwrap().to_be_bytes()))
		.collect()
}

#[test]
fn every_unit_of_a_large_run_is_known_to_the_next_one() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let unit_list = numbered_list(0..UNIT_COUNT);
	let mut first = scratch.store.ledger(&work).unwrap();
	for batch in unit_list.chunks(BATCH) {
		first.add(batch).unwrap();
	}
	let next = scratch.store.ledger(&work).unwrap();
	assert_eq!(next.len(), UNIT_COUNT);
	let unknown_count = unit_list.iter().filter(|key| !next.contains(key)).count();
	assert_eq!(unknown_count, 0);
}

#[test]
fn unit_added_beside_a_grown_ledger_loses_none() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let mut beside = scratch.store.ledger(&work).unwrap();
	let unit_list = numbered_list(0..LEDGER_LIMIT + 1);
	let mut first = scratch.store.ledger(&work).unwrap();
	first.add(&unit_list).unwrap();
	beside.add(&[sample_key("beside")]).unwrap();
	let next = scratch.store.ledger(&work).unwrap();
	assert_eq!(next.len(), LEDGER_LIMIT + 2);
	assert!(next.contains(&sample_key("beside")));
}

#[test]
fn ledger_filled_over_several_runs_loses_none() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	for (run, batch) in numbered_list(0..UNIT_COUNT).chunks(BATCH).enumerate() {
		scratch.store.ledger(&work).unwrap().add(batch).unwrap();
		let known = scratch.store.ledger(&work).unwrap().len();
		assert_eq!(known, BATCH * (run + 1));
	}
}

#[test]
fn full_ledger_of_an_older_version_grows_once() {
	let scratch = ScratchStore::new().unwrap();
	let work = sample_key("lint");
	let byte_list: Vec<u8> = numbered_list(0..LEDGER_LIMIT)
		.iter()
		.flat_map(|key| key.to_byte_array())
		.collect();
	fs::write(scratch.foreign("ledger", &work), byte_list).unwrap();
	let mut ledger = scratch.store.ledger(&work).unwrap();
	ledger.add(&[sample_key("late")]).unwrap();
	let next = scratch.store.ledger(&work).unwrap();
	assert_eq!(next.len(), LEDGER_LIMIT + 1);
}
