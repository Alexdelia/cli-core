use std::future;
use std::io;
use std::os::fd::{BorrowedFd, OwnedFd};

use rustix::fs::{Mode, OFlags, fcntl_getfl, fcntl_setfl, open};
use rustix::termios::ttyname;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::unix::pipe::{Receiver, Sender};

const KEY_CHUNK: usize = 4096;
pub(super) const PENDING_LIMIT: usize = 64 * 1024;

pub(crate) struct StdinForward {
	keyboard: Receiver,
	master: Option<Sender>,
	pending: Vec<u8>,
}

impl StdinForward {
	pub(crate) fn forward(&mut self, key: &[u8]) {
		let room = self
			.master
			.as_ref()
			.map_or(0, |_| PENDING_LIMIT.saturating_sub(self.pending.len()));
		let (kept, dropped) = key.split_at(key.len().min(room));
		self.pending.extend_from_slice(kept);
		if !dropped.is_empty() {
			tracing::debug!(
				"dropped {} input bytes the child is not reading",
				dropped.len()
			);
		}
	}

	pub(crate) async fn key(&mut self) -> Option<Vec<u8>> {
		let mut buffer = [0; KEY_CHUNK];
		loop {
			tokio::select! {
				biased;
				written = write_pending(&mut self.master, &self.pending) => {
					self.written(written);
				}
				read = self.keyboard.read(&mut buffer) => {
					return read
						.ok()
						.filter(|count| *count > 0)
						.and_then(|count| buffer.get(..count))
						.map(<[u8]>::to_vec);
				}
			}
		}
	}

	pub(crate) fn open(input: BorrowedFd<'_>, master: Option<OwnedFd>) -> io::Result<Self> {
		let keyboard = fresh_open(input).and_then(Receiver::from_owned_fd_unchecked)?;
		master.map(writer).transpose().map(|sender| Self {
			keyboard,
			master: sender,
			pending: Vec::new(),
		})
	}

	fn written(&mut self, written: io::Result<usize>) {
		match written {
			Ok(count) => {
				drop(self.pending.drain(..count));
			}
			Err(error) => {
				tracing::debug!("cannot forward the input to the child: {error}");
				self.master = None;
				self.pending.clear();
			}
		}
	}
}

async fn write_pending(master: &mut Option<Sender>, pending: &[u8]) -> io::Result<usize> {
	match master.as_mut() {
		Some(sender) if !pending.is_empty() => sender.write(pending).await,
		_ => future::pending().await,
	}
}

fn fresh_open(input: BorrowedFd<'_>) -> io::Result<OwnedFd> {
	ttyname(input, Vec::new())
		.and_then(|name| {
			open(
				name.as_c_str(),
				OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC,
				Mode::empty(),
			)
		})
		.map_err(io::Error::from)
}

fn writer(master: OwnedFd) -> io::Result<Sender> {
	nonblocking(master).and_then(Sender::from_owned_fd_unchecked)
}

fn nonblocking(master: OwnedFd) -> io::Result<OwnedFd> {
	fcntl_getfl(&master)
		.and_then(|status| fcntl_setfl(&master, status | OFlags::NONBLOCK))
		.map(|()| master)
		.map_err(io::Error::from)
}
