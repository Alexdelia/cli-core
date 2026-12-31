use std::fmt::{self, Display, Formatter};
use std::fs::Metadata;
use std::os::unix::fs::MetadataExt as _;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LedgerState {
	inode: u64,
	nanosecond: i64,
	second: i64,
	size: u64,
}

impl LedgerState {
	pub(super) const fn has_grown_from(self, earlier: Self) -> bool {
		self.inode == earlier.inode && self.size > earlier.size
	}

	pub(super) fn of(metadata: &Metadata) -> Self {
		Self {
			inode: metadata.ino(),
			nanosecond: metadata.ctime_nsec(),
			second: metadata.ctime(),
			size: metadata.size(),
		}
	}
}

impl Display for LedgerState {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		write!(
			f,
			"{inode}-{size}-{second}.{nanosecond:09}",
			inode = self.inode,
			nanosecond = self.nanosecond,
			second = self.second,
			size = self.size,
		)
	}
}
