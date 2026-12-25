#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StoreSize {
	pub byte_count: u64,
	pub file_count: u64,
}

impl StoreSize {
	pub(super) const fn add_file(&mut self, byte_count: u64) {
		self.byte_count = self.byte_count.saturating_add(byte_count);
		self.file_count = self.file_count.saturating_add(1);
	}
}
