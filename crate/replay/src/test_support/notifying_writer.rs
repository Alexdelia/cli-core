use std::io::{self, Write};
use std::sync::mpsc::Sender;

use ui::test_support::shared_buffer::SharedBuffer;

#[derive(Debug)]
pub(crate) struct NotifyingWriter {
	buffer: SharedBuffer,
	written: Sender<()>,
}

impl NotifyingWriter {
	pub(crate) const fn new(buffer: SharedBuffer, written: Sender<()>) -> Self {
		Self { buffer, written }
	}
}

impl Write for NotifyingWriter {
	fn flush(&mut self) -> io::Result<()> {
		self.buffer.flush()
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.buffer.write(buf).inspect(|_| {
			let _unreceived = self.written.send(());
		})
	}
}
