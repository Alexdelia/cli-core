use std::fmt;

use twox_hash::XxHash3_128;

use crate::{ContentHash, Key};

const DOMAIN_TAG: u8 = 0;
const VERSION_TAG: u8 = 1;
const TEXT_TAG: u8 = 2;
const BYTE_LIST_TAG: u8 = 3;
const COUNT_TAG: u8 = 4;
const ABSENT_TEXT_TAG: u8 = 5;
const PRESENT_TEXT_TAG: u8 = 6;
const KEY_TAG: u8 = 7;

#[derive(Clone)]
pub struct KeyEncoder {
	hasher: XxHash3_128,
}

impl KeyEncoder {
	#[must_use]
	pub fn key(&self) -> Key {
		Key::of_content(ContentHash::of_hasher(&self.hasher))
	}

	#[must_use]
	pub fn new(domain: &str, version: u32) -> Self {
		let mut encoder = Self {
			hasher: XxHash3_128::new(),
		};
		encoder.push_field(DOMAIN_TAG, domain.as_bytes());
		encoder.push_field(VERSION_TAG, &version.to_le_bytes());
		encoder
	}

	pub fn push_byte_list(&mut self, byte_list: &[u8]) {
		self.push_field(BYTE_LIST_TAG, byte_list);
	}

	pub fn push_count(&mut self, count: usize) {
		self.push_field(COUNT_TAG, &wide(count).to_le_bytes());
	}

	fn push_field(&mut self, tag: u8, byte_list: &[u8]) {
		self.hasher.write(&[tag]);
		self.hasher.write(&wide(byte_list.len()).to_le_bytes());
		self.hasher.write(byte_list);
	}

	pub fn push_key(&mut self, key: &Key) {
		self.push_field(KEY_TAG, &key.to_byte_array());
	}

	pub fn push_optional_text(&mut self, text: Option<&str>) {
		match text {
			Some(present) => self.push_field(PRESENT_TEXT_TAG, present.as_bytes()),
			None => self.push_field(ABSENT_TEXT_TAG, &[]),
		}
	}

	pub fn push_text(&mut self, text: &str) {
		self.push_field(TEXT_TAG, text.as_bytes());
	}
}

impl fmt::Debug for KeyEncoder {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("KeyEncoder")
			.field("key", &self.key())
			.finish_non_exhaustive()
	}
}

fn wide(count: usize) -> u64 {
	u64::try_from(count).unwrap_or(u64::MAX)
}
