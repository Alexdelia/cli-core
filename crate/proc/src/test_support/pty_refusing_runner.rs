use std::io;
use std::path::Path;

use clock::Clock;
use ui::TerminalSize;

use crate::program::{Program, UninheritedEnv};
use crate::real::Real;
use crate::real::pty_pair::{OutputProcessing, PtyPair};
use crate::real::runner::spawn_child;
use crate::runner::{Child, Runner, SpawnError};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PtyRefusingRunner;

impl Runner for PtyRefusingRunner {
	fn check_directory(&self, cwd: &Path) -> io::Result<()> {
		Real::new(UninheritedEnv::NONE).check_directory(cwd)
	}

	fn spawn<'clock>(
		&self,
		program: &Program,
		size: Option<TerminalSize>,
		_clock: &'clock dyn Clock,
	) -> Result<Box<dyn Child + 'clock>, SpawnError> {
		spawn_child(program, UninheritedEnv::NONE, size, refuse_pty)
	}
}

fn refuse_pty(_size: Option<TerminalSize>, _processing: OutputProcessing) -> io::Result<PtyPair> {
	Err(io::Error::from(io::ErrorKind::NotFound))
}
