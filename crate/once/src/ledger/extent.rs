use std::fs::File;
use std::io;

use crate::Key;
use crate::place::READ_LIMIT;

#[derive(Clone, Copy, Debug)]
pub(super) struct Extent {
	record_count: usize,
}

impl Extent {
	pub(super) fn byte_count(self) -> u64 {
		u64::try_from(self.record_count.saturating_mul(Key::BYTE_COUNT)).unwrap_or(u64::MAX)
	}

	pub(super) const fn is_empty(self) -> bool {
		self.record_count == 0
	}

	pub(super) fn of(file: &File) -> io::Result<Self> {
		file.metadata().map(|metadata| Self {
			record_count: usize::try_from(metadata.len())
				.ok()
				.filter(|byte_count| *byte_count <= READ_LIMIT)
				.unwrap_or_default()
				.div_euclid(Key::BYTE_COUNT),
		})
	}

	pub(super) const fn record_count_with(self, key_list: &[Key]) -> usize {
		self.record_count.saturating_add(key_list.len())
	}
}
