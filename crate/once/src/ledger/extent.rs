use std::fs::{File, Metadata};
use std::io;

use crate::Key;
use crate::place::READ_LIMIT;

#[derive(Clone, Copy, Debug)]
pub(super) struct Extent {
	record_count: usize,
}

impl Extent {
	pub(super) const fn after(self, earlier: Self) -> Self {
		Self {
			record_count: self.record_count.saturating_sub(earlier.record_count),
		}
	}

	pub(super) const fn before_last(self) -> Self {
		Self {
			record_count: self.record_count.saturating_sub(1),
		}
	}

	pub(super) fn byte_count(self) -> u64 {
		u64::try_from(self.record_count.saturating_mul(Key::BYTE_COUNT)).unwrap_or(u64::MAX)
	}

	pub(super) const fn is_empty(self) -> bool {
		self.record_count == 0
	}

	pub(super) fn last_offset(self) -> u64 {
		self.before_last().byte_count()
	}

	pub(super) fn measured(metadata: &Metadata) -> Self {
		Self {
			record_count: usize::try_from(metadata.len())
				.ok()
				.filter(|byte_count| *byte_count <= READ_LIMIT)
				.unwrap_or_default()
				.div_euclid(Key::BYTE_COUNT),
		}
	}

	pub(super) fn of(file: &File) -> io::Result<Self> {
		file.metadata().map(|metadata| Self::measured(&metadata))
	}

	pub(super) const fn record_count_with(self, key_list: &[Key]) -> usize {
		self.record_count.saturating_add(key_list.len())
	}
}
