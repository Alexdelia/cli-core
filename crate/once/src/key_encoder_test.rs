use std::collections::BTreeSet;
use std::slice;

use proptest::prelude::*;

use crate::test_support::{fixed_seed, sample_key};
use crate::{Key, KeyEncoder};

#[derive(Clone, Debug, PartialEq)]
enum Field {
	ByteList(Vec<u8>),
	Count(usize),
	Key(Key),
	OptionalText(Option<String>),
	Text(String),
}

fn pushed(mut encoder: KeyEncoder, field_list: &[Field]) -> KeyEncoder {
	for field in field_list.iter().cloned() {
		match field {
			Field::ByteList(byte_list) => encoder.push_byte_list(&byte_list),
			Field::Count(count) => encoder.push_count(count),
			Field::Key(key) => encoder.push_key(&key),
			Field::OptionalText(content) => encoder.push_optional_text(content.as_deref()),
			Field::Text(content) => encoder.push_text(&content),
		}
	}
	encoder
}

fn key_of(field_list: &[Field]) -> Key {
	pushed(KeyEncoder::new("demo", 1), field_list).key()
}

fn text(content: &str) -> Field {
	Field::Text(content.to_owned())
}

fn field() -> impl Strategy<Value = Field> {
	prop_oneof![
		prop::collection::vec(0_u8..2, 0..3).prop_map(Field::ByteList),
		(0_usize..3).prop_map(Field::Count),
		"[ab]{0,2}".prop_map(|name| Field::Key(sample_key(&name))),
		prop::option::of("[ab]{0,2}").prop_map(Field::OptionalText),
		"[ab\0]{0,2}".prop_map(Field::Text),
	]
}

proptest! {
	#![proptest_config(fixed_seed())]

	#[test]
	fn key_is_equal_only_for_equal_field_list(
		left in prop::collection::vec(field(), 0..3),
		right in prop::collection::vec(field(), 0..3),
	) {
		prop_assert_eq!(left == right, key_of(&left) == key_of(&right));
	}

	#[test]
	fn moving_a_field_boundary_changes_the_key(content in "[a-c]{1,8}", cut in 0_usize..8) {
		let (head, tail) = content.split_at(cut.min(content.len()));
		let whole = key_of(&[text(&content), text("")]);
		let split = key_of(&[text(head), text(tail)]);
		prop_assert_eq!(whole == split, tail.is_empty());
	}
}

#[test]
fn every_field_type_of_the_same_content_gives_another_key() {
	let nested = sample_key("a");
	let field_list = [
		text("a"),
		Field::ByteList(b"a".to_vec()),
		Field::OptionalText(Some("a".to_owned())),
		Field::OptionalText(Some(String::new())),
		Field::OptionalText(None),
		text(""),
		Field::ByteList(Vec::new()),
		Field::Count(0),
		Field::ByteList(0_u64.to_le_bytes().to_vec()),
		Field::Key(nested),
		text(&nested.to_string()),
		Field::ByteList(nested.to_byte_array().to_vec()),
	];
	let key_set: BTreeSet<Key> = field_list
		.iter()
		.map(|field| key_of(slice::from_ref(field)))
		.collect();
	assert_eq!(key_set.len(), field_list.len());
}

#[test]
fn domain_and_version_separate_the_same_field_list() {
	let field_list = [text("a")];
	let key_set: BTreeSet<Key> = [("demo", 1), ("demo", 2), ("dem", 1), ("", 1)]
		.map(|(domain, version)| pushed(KeyEncoder::new(domain, version), &field_list).key())
		.into();
	assert_eq!(key_set.len(), 4);
}

#[test]
fn clone_continues_from_the_same_prefix() {
	let prefix = pushed(KeyEncoder::new("demo", 1), &[text("a")]);
	let mut branch = prefix.clone();
	branch.push_text("b");
	assert_eq!(prefix.key(), key_of(&[text("a")]));
	assert_eq!(branch.key(), key_of(&[text("a"), text("b")]));
}

#[test]
fn key_stays_the_same_across_release() {
	let key = key_of(&[text("a"), Field::Count(3), Field::OptionalText(None)]);
	assert_eq!(key.to_string(), "0c087d00ece71a47641ec371c944a9eb");
}

#[test]
fn debug_names_the_current_key() {
	let encoder = KeyEncoder::new("demo", 1);
	assert_eq!(
		format!("{encoder:?}"),
		format!("KeyEncoder {{ key: {key:?}, .. }}", key = encoder.key())
	);
}
