use std::io::{self, BufWriter, Write};

use super::buffer_capacity::BUFFER_CAPACITY;

pub(super) struct FusedWriter<W: Write>(Option<BufWriter<W>>);

impl<W: Write> FusedWriter<W> {
	fn attempt<O>(&mut self, operation: O) -> io::Result<()>
	where
		O: FnOnce(&mut BufWriter<W>) -> io::Result<()>,
	{
		let attempted = self.0.as_mut().map_or(Ok(()), operation);
		if attempted.is_err() {
			self.0 = None;
		}
		attempted
	}

	pub(super) const fn blown() -> Self {
		Self(None)
	}

	pub(super) fn flush(&mut self) -> io::Result<()> {
		self.attempt(Write::flush)
	}

	pub(super) const fn is_blown(&self) -> bool {
		self.0.is_none()
	}

	pub(super) fn new(writer: W) -> Self {
		Self(Some(BufWriter::with_capacity(BUFFER_CAPACITY, writer)))
	}

	pub(super) fn write(&mut self, byte_list: &[u8]) -> io::Result<()> {
		self.attempt(|writer| writer.write_all(byte_list))
	}
}
