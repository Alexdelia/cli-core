use std::fs::File;
use std::io;

use crate::Key;

#[derive(Clone, Copy, Debug)]
pub(super) struct Extent {
	record_count: usize,
}

impl Extent {
	pub(super) fn byte_count(self) -> u64 {
		u64::try_from(self.record_count.saturating_mul(Key::BYTE_COUNT)).unwrap_or(u64::MAX)
	}

	pub(super) fn of(file: &File) -> io::Result<Self> {
		file.metadata().map(|metadata| Self {
			record_count: usize::try_from(metadata.len())
				.unwrap_or(usize::MAX)
				.div_euclid(Key::BYTE_COUNT),
		})
	}

	pub(super) const fn record_count(self) -> usize {
		self.record_count
	}
}
