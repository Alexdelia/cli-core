use std::io;
use std::os::fd::OwnedFd;
use std::path::Path;
use std::pin::Pin;

use clock::Clock;
use ui::TerminalSize;

use super::{ChildEvent, Signal, SpawnError};
use crate::program::Program;

pub type LocalFuture<'future, T> = Pin<Box<dyn Future<Output = T> + 'future>>;

pub trait Runner {
	fn check_directory(&self, cwd: &Path) -> io::Result<()>;

	fn spawn<'clock>(
		&self,
		program: &Program,
		size: Option<TerminalSize>,
		clock: &'clock dyn Clock,
	) -> Result<Box<dyn Child + 'clock>, SpawnError>;
}

pub trait Child {
	fn group_alive(&self) -> bool;

	fn has_exited(&mut self) -> bool {
		false
	}

	fn is_group_only(&self) -> bool {
		false
	}

	fn kill_session(&mut self) {}

	fn next(&mut self) -> LocalFuture<'_, Option<ChildEvent>>;

	fn note_session(&mut self, _before: Signal) {}

	fn pid(&self) -> Option<u32>;

	fn resize(&mut self, size: TerminalSize) -> io::Result<()>;

	fn signal(&mut self, signal: Signal) -> io::Result<()>;

	fn signal_leader(&mut self, signal: Signal) -> io::Result<()> {
		self.signal(signal)
	}

	fn signal_leader_child(&mut self, signal: Signal) -> io::Result<()> {
		self.signal_leader(signal)
	}

	fn take_input(&mut self) -> Option<OwnedFd> {
		None
	}
}
