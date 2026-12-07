use std::io;
use std::os::fd::{AsFd as _, BorrowedFd, OwnedFd};
use std::pin::pin;
use std::time::Duration;

use clock::Clock;
use rustix::io::write;
use rustix::termios::{LocalModes, tcgetattr};
use ui::TerminalSize;

use crate::real::output_source::OutputSource as _;
use crate::real::pty_master::PtyMaster;
use crate::real::pty_pair::{OutputProcessing, PtyPair};

const CUE_POLL: Duration = Duration::from_millis(10);
const READ_CHUNK: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
	Raw,
	Shown(&'static [u8]),
}

#[derive(Debug)]
pub struct UserTerminal {
	master: PtyMaster,
	screen: Vec<u8>,
}

impl UserTerminal {
	pub async fn alongside<T, F>(
		&mut self,
		clock: &dyn Clock,
		task: F,
		script: Vec<(Cue, Vec<u8>)>,
	) -> T
	where
		F: Future<Output = T>,
	{
		let mut running = pin!(task);
		let mut chunk = [0; READ_CHUNK];
		let mut cue_list = script.into_iter().peekable();
		loop {
			while let Some((_, key)) = cue_list.next_if(|entry| self.cued(entry.0)) {
				drop(self.press(&key));
			}
			tokio::select! {
				biased;
				value = &mut running => return value,
				_ = self.read_chunk(&mut chunk) => {}
				() = clock.sleep(CUE_POLL) => {}
			}
		}
	}

	fn cued(&self, cue: Cue) -> bool {
		match cue {
			Cue::Raw => self.is_cooked().is_ok_and(|cooked| !cooked),
			Cue::Shown(text) => self.shows(text),
		}
	}

	pub(crate) fn into_screen(self) -> Vec<u8> {
		self.screen
	}

	pub fn is_cooked(&self) -> io::Result<bool> {
		tcgetattr(self.master.as_fd())
			.map(|termios| {
				termios
					.local_modes
					.contains(LocalModes::ICANON | LocalModes::ECHO)
			})
			.map_err(io::Error::from)
	}

	pub(crate) fn master(&self) -> BorrowedFd<'_> {
		self.master.as_fd()
	}

	pub(crate) const fn new(master: PtyMaster) -> Self {
		Self {
			master,
			screen: Vec::new(),
		}
	}

	pub fn open(size: TerminalSize) -> io::Result<(Self, OwnedFd)> {
		PtyPair::open(Some(size), OutputProcessing::Off).map(|pair| {
			let (master, slave) = pair.into_parts();
			(Self::new(master), slave)
		})
	}

	pub fn press(&self, key: &[u8]) -> io::Result<()> {
		write(self.master.as_fd(), key)
			.map(drop)
			.map_err(io::Error::from)
	}

	async fn read_chunk(&mut self, chunk: &mut [u8]) -> io::Result<usize> {
		self.master.read_into(chunk).await.inspect(|&count| {
			self.screen
				.extend_from_slice(chunk.get(..count).unwrap_or_default());
		})
	}

	pub async fn read_until<F>(&mut self, shown: F) -> io::Result<()>
	where
		F: Fn(&[u8]) -> bool,
	{
		let mut chunk = [0; READ_CHUNK];
		let mut read = Ok(READ_CHUNK);
		while matches!(read, Ok(count) if count > 0) && !shown(&self.screen) {
			read = self.read_chunk(&mut chunk).await;
		}
		read.map(drop)
	}

	#[must_use]
	pub fn screen(&self) -> &[u8] {
		&self.screen
	}

	#[must_use]
	pub fn shows(&self, text: &[u8]) -> bool {
		self.screen.windows(text.len()).any(|window| window == text)
	}
}
