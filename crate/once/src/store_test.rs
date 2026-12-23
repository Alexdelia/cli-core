use std::path::Path;

use crate::Store;
use crate::test_support::{NOW, sample_key};

#[test]
fn opening_and_reading_creates_nothing() {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path().join("once");
	let store = Store::open(&root);
	let key = sample_key("lint");
	assert_eq!(store.root(), root);
	assert_eq!(store.value(&key, NOW).unwrap(), None);
	assert!(store.ledger(&key).unwrap().is_empty());
	assert_eq!(store.record_list(&key).unwrap(), Vec::<Vec<u8>>::new());
	assert_eq!(store.flight(&key).holder().unwrap(), None);
	assert!(!root.exists());
}

#[test]
fn debug_names_the_root() {
	let store = Store::open(Path::new("/cache/demo"));
	assert_eq!(format!("{store:?}"), r#"Store { root: "/cache/demo", .. }"#);
}
