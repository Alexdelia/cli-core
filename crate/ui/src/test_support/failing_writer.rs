use std::io::{self, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::path::Path;

use super::shared_buffer::SharedBuffer;

#[derive(Clone, Copy, Debug)]
enum Budget {
	Byte(usize),
	Write(usize),
}

impl Budget {
	fn spend(&mut self, byte_count: usize) -> io::Result<usize> {
		match *self {
			Self::Byte(0) => Err(io::ErrorKind::BrokenPipe.into()),
			Self::Byte(remaining) => {
				let accepted = byte_count.min(remaining);
				*self = Self::Byte(remaining.saturating_sub(accepted));
				Ok(accepted)
			}
			Self::Write(remaining) => {
				*self = Self::Write(remaining.checked_sub(1).ok_or(io::ErrorKind::StorageFull)?);
				Ok(byte_count)
			}
		}
	}
}

#[derive(Debug)]
pub struct FailingWriter<W = SharedBuffer> {
	accepted: W,
	budget: Budget,
}

impl FailingWriter {
	#[must_use]
	pub fn after(accepted_write_count: usize) -> Self {
		Self::recording(accepted_write_count, SharedBuffer::default())
	}

	#[must_use]
	pub fn after_byte(accepted_byte_count: usize) -> Self {
		Self {
			accepted: SharedBuffer::default(),
			budget: Budget::Byte(accepted_byte_count),
		}
	}
}

impl<W> FailingWriter<W> {
	#[must_use]
	pub const fn recording(accepted_write_count: usize, accepted: W) -> Self {
		Self {
			accepted,
			budget: Budget::Write(accepted_write_count),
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
		let accepted = self.budget.spend(buf.len())?;
		self.accepted.write(buf.get(..accepted).unwrap_or_default())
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
