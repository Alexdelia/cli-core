use std::io;

use jiff::Timestamp;

use super::capacity::Capacity;
use super::key_set::KeySet;
use super::ledger_file::{append, load};
use crate::Key;
use crate::place::{Place, retry_missing};

#[derive(Debug)]
pub struct Ledger {
	capacity: Capacity,
	known: KeySet,
	now: Timestamp,
	place: Place,
}

impl Ledger {
	pub fn add(&mut self, key_list: &[Key]) -> io::Result<()> {
		let fresh_list = self.fresh_list(key_list);
		if fresh_list.is_empty() {
			return Ok(());
		}
		retry_missing(|| append(&self.place, &fresh_list, self.capacity, self.now)).map(
			|capacity| {
				self.capacity = capacity;
				self.known.extend(fresh_list);
			},
		)
	}

	#[must_use]
	pub fn contains(&self, key: &Key) -> bool {
		self.known.contains(key)
	}

	fn fresh_list(&self, key_list: &[Key]) -> Vec<Key> {
		let mut seen = KeySet::default();
		key_list
			.iter()
			.filter(|key| !self.known.contains(key) && seen.insert(**key))
			.copied()
			.collect()
	}

	#[must_use]
	pub fn is_empty(&self) -> bool {
		self.known.is_empty()
	}

	#[must_use]
	pub fn len(&self) -> usize {
		self.known.len()
	}

	pub(crate) fn load(place: Place, now: Timestamp) -> io::Result<Self> {
		load(&place, now).map(|record_list| Self {
			capacity: Capacity::newest_mark(&record_list).unwrap_or_else(|| Capacity::since(now)),
			known: record_list
				.into_iter()
				.filter(|record| Capacity::marked(*record).is_none())
				.collect(),
			now,
			place,
		})
	}
}
