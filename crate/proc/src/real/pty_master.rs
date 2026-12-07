use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use rustix::io::Errno;
use tokio::io::AsyncReadExt as _;
use tokio::net::unix::pipe::Receiver;

use super::output_source::OutputSource;

#[derive(Debug)]
pub(crate) struct PtyMaster {
	receiver: Receiver,
}

impl PtyMaster {
	pub(super) fn new(fd: OwnedFd) -> io::Result<Self> {
		Receiver::from_owned_fd_unchecked(fd).map(|receiver| Self { receiver })
	}
}

impl AsFd for PtyMaster {
	fn as_fd(&self) -> BorrowedFd<'_> {
		self.receiver.as_fd()
	}
}

impl OutputSource for PtyMaster {
	const TERMINAL: bool = true;

	async fn read_into(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
		end_at_hang_up(self.receiver.read(buffer).await)
	}
}

pub(super) fn end_at_hang_up(read: io::Result<usize>) -> io::Result<usize> {
	read.or_else(|error| match Errno::from_io_error(&error) {
		Some(Errno::IO) => Ok(0),
		_ => Err(error),
	})
}
