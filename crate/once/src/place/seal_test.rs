use proptest::prelude::*;

use super::seal::{sealed, unsealed};
use crate::test_support::fixed_seed;

proptest! {
	#![proptest_config(fixed_seed())]

	#[test]
	fn seal_opens_only_when_intact(
		content in prop::collection::vec(any::<u8>(), 0..64),
		cut in any::<prop::sample::Index>(),
	) {
		let intact = sealed(&content);
		prop_assert_eq!(unsealed(&intact), Some(content.as_slice()));
		prop_assert_eq!(unsealed(&intact[..cut.index(intact.len())]), None);
	}
}
