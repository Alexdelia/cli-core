use std::io;

use jiff::Timestamp;

use super::capacity::Capacity;
use super::key_set::KeySet;
use super::ledger_file::append;
use super::ledger_reading::{LedgerPosition, LedgerReading, load, read_since};
use crate::Key;
use crate::place::{Place, retry_missing};

#[derive(Debug)]
pub struct Ledger {
	capacity: Capacity,
	known: KeySet,
	now: Timestamp,
	place: Place,
	position: Option<LedgerPosition>,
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
		load(&place, now).map(|reading| Self {
			capacity: Capacity::newest_mark(&reading.record_list)
				.unwrap_or_else(|| Capacity::since(now)),
			known: known_set(&reading.record_list),
			now,
			place,
			position: reading.position,
		})
	}

	pub fn refresh(&mut self) -> io::Result<bool> {
		read_since(&self.place, self.position)
			.map(|found| found.is_some_and(|reading| self.take(reading)))
	}

	fn take(&mut self, reading: LedgerReading) -> bool {
		let LedgerReading {
			is_whole,
			position,
			record_list,
		} = reading;
		self.position = position;
		if let Some(capacity) = Capacity::newest_mark(&record_list) {
			self.capacity = capacity;
		}
		let read_set = known_set(&record_list);
		if is_whole {
			let has_changed = read_set != self.known;
			self.known = read_set;
			has_changed
		} else {
			let known_count = self.known.len();
			self.known.extend(read_set);
			self.known.len() > known_count
		}
	}
}

fn known_set(record_list: &[Key]) -> KeySet {
	record_list
		.iter()
		.filter(|record| Capacity::marked(**record).is_none())
		.copied()
		.collect()
}
