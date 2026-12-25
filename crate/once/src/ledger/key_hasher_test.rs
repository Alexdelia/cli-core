use std::collections::BTreeSet;
use std::hash::{BuildHasher as _, BuildHasherDefault};

use super::key_hasher::KeyHasher;
use crate::test_support::sample_key;

const KEY_COUNT: usize = 1000;

#[test]
fn every_key_gets_its_own_hash() {
	let builder = BuildHasherDefault::<KeyHasher>::default();
	let hash_set: BTreeSet<u64> = (0..KEY_COUNT)
		.map(|index| builder.hash_one(sample_key(&index.to_string())))
		.collect();
	assert_eq!(hash_set.len(), KEY_COUNT);
}
