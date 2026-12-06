use std::io::{self, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::path::Path;

use super::shared_buffer::SharedBuffer;

#[derive(Debug)]
pub struct FailingWriter<W = SharedBuffer> {
	accepted: W,
	accepted_write_count: usize,
}

impl FailingWriter {
	#[must_use]
	pub fn after(accepted_write_count: usize) -> Self {
		Self::recording(accepted_write_count, SharedBuffer::default())
	}
}

impl<W> FailingWriter<W> {
	#[must_use]
	pub const fn recording(accepted_write_count: usize, accepted: W) -> Self {
		Self {
			accepted,
			accepted_write_count,
		}
	}
}

impl<W: AsRawFd> AsRawFd for FailingWriter<W> {
	fn as_raw_fd(&self) -> RawFd {
		self.accepted.as_raw_fd()
	}
}

impl<W: Write> Write for FailingWriter<W> {
	fn flush(&mut self) -> io::Result<()> {
		self.accepted.flush()
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.accepted_write_count = self
			.accepted_write_count
			.checked_sub(1)
			.ok_or(io::ErrorKind::StorageFull)?;
		self.accepted.write(buf)
	}
}

pub fn failing_event_opener(
	accepted_write_count: usize,
) -> impl Fn(&Path) -> io::Result<Box<dyn Write + Send>> {
	recording_event_opener(accepted_write_count, SharedBuffer::default())
}

pub fn recording_event_opener(
	accepted_write_count: usize,
	accepted: SharedBuffer,
) -> impl Fn(&Path) -> io::Result<Box<dyn Write + Send>> {
	move |_run_dir: &Path| -> io::Result<Box<dyn Write + Send>> {
		Ok(Box::new(FailingWriter::recording(
			accepted_write_count,
			accepted.clone(),
		)))
	}
}
