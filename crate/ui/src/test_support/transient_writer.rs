use std::io::{self, Write};

use super::shared_buffer::SharedBuffer;

#[derive(Debug)]
pub(crate) struct TransientWriter {
	accepted: SharedBuffer,
	failing_write_index: usize,
	write_count: usize,
}

impl TransientWriter {
	pub(crate) const fn failing_once_at(
		failing_write_index: usize,
		accepted: SharedBuffer,
	) -> Self {
		Self {
			accepted,
			failing_write_index,
			write_count: 0,
		}
	}
}

impl Write for TransientWriter {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		let index = self.write_count;
		self.write_count = self.write_count.saturating_add(1);
		if index == self.failing_write_index {
			return Err(io::Error::from(io::ErrorKind::StorageFull));
		}
		self.accepted.write(buf)
	}
}
