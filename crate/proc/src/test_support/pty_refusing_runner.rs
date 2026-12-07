use std::io;
use std::path::Path;

use clock::Clock;
use ui::TerminalSize;

use crate::program::{Program, UninheritedEnv};
use crate::real::directory_check::check_directory;
use crate::real::pty_pair::{OutputProcessing, PtyPair};
use crate::real::runner::spawn_child;
use crate::runner::{Child, Runner, SpawnError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PtyRefusingRunner {
	uninherited: UninheritedEnv,
}

impl PtyRefusingRunner {
	#[must_use]
	pub const fn new(uninherited: UninheritedEnv) -> Self {
		Self { uninherited }
	}
}

impl Default for PtyRefusingRunner {
	fn default() -> Self {
		Self::new(UninheritedEnv::NONE)
	}
}

impl Runner for PtyRefusingRunner {
	fn check_directory(&self, cwd: &Path) -> io::Result<()> {
		check_directory(cwd)
	}

	fn spawn<'clock>(
		&self,
		program: &Program,
		size: Option<TerminalSize>,
		_clock: &'clock dyn Clock,
	) -> Result<Box<dyn Child + 'clock>, SpawnError> {
		spawn_child(program, self.uninherited, size, refuse_pty)
	}
}

fn refuse_pty(_size: Option<TerminalSize>, _processing: OutputProcessing) -> io::Result<PtyPair> {
	Err(io::Error::from(io::ErrorKind::NotFound))
}
