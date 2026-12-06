use std::io::{self, Cursor, Read, Seek, SeekFrom};

pub(crate) struct CountingReader {
	inner: Cursor<Vec<u8>>,
	read_byte_count: usize,
}

impl CountingReader {
	pub(crate) const fn new(byte_list: Vec<u8>) -> Self {
		Self {
			inner: Cursor::new(byte_list),
			read_byte_count: 0,
		}
	}

	pub(crate) const fn read_byte_count(&self) -> usize {
		self.read_byte_count
	}
}

impl Read for CountingReader {
	fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
		self.inner
			.read(buf)
			.inspect(|read| self.read_byte_count = self.read_byte_count.saturating_add(*read))
	}
}

impl Seek for CountingReader {
	fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
		self.inner.seek(pos)
	}
}
