use std::io;
use std::path::Path;

use clock::Clock;
use ui::TerminalSize;

use super::attached_child::AttachedChild;
use super::directory_check::check_directory;
use super::passthrough_child::spawn_passthrough;
use super::process_child::ProcessChild;
use super::pty_child::{spawn_pty, spawn_stderr_pty};
use super::pty_pair::{OutputProcessing, PtyPair};
use super::spawn::{spawn_attached, spawn_piped};
use crate::program::{Program, UninheritedEnv, Wiring};
use crate::runner::{Child, Runner, SpawnError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Real {
	uninherited: UninheritedEnv,
}

type PtySpawn<'child> =
	fn(&Program, UninheritedEnv, PtyPair) -> Result<Box<dyn Child + 'child>, SpawnError>;

impl Real {
	#[must_use]
	pub const fn new(uninherited: UninheritedEnv) -> Self {
		Self { uninherited }
	}
}

impl Runner for Real {
	fn check_directory(&self, cwd: &Path) -> io::Result<()> {
		check_directory(cwd)
	}

	fn spawn<'clock>(
		&self,
		program: &Program,
		size: Option<TerminalSize>,
		_clock: &'clock dyn Clock,
	) -> Result<Box<dyn Child + 'clock>, SpawnError> {
		spawn_child(program, self.uninherited, size, PtyPair::open)
	}
}

pub(crate) fn spawn_child<'child, F>(
	program: &Program,
	uninherited: UninheritedEnv,
	size: Option<TerminalSize>,
	open_pty: F,
) -> Result<Box<dyn Child + 'child>, SpawnError>
where
	F: FnOnce(Option<TerminalSize>, OutputProcessing) -> io::Result<PtyPair>,
{
	match program.wiring() {
		Wiring::Attached => spawn_attached(program, uninherited).map(AttachedChild::boxed),
		Wiring::Passthrough => {
			spawn_on_terminal(program, uninherited, open_pty(size, OutputProcessing::On))
		}
		Wiring::Pipe => spawn_on_pipe_set(program, uninherited),
		Wiring::Pty => spawn_on_pty(
			program,
			uninherited,
			open_pty(size, OutputProcessing::Off),
			spawn_pty,
		),
		Wiring::StderrPty => spawn_on_pty(
			program,
			uninherited,
			open_pty(size, OutputProcessing::Off),
			spawn_stderr_pty,
		),
	}
}

fn spawn_on_terminal<'child>(
	program: &Program,
	uninherited: UninheritedEnv,
	opened: io::Result<PtyPair>,
) -> Result<Box<dyn Child + 'child>, SpawnError> {
	opened
		.map_err(SpawnError::other)
		.map_or_else(Err, |pair| spawn_passthrough(program, uninherited, pair))
}

fn spawn_on_pty<'child>(
	program: &Program,
	uninherited: UninheritedEnv,
	opened: io::Result<PtyPair>,
	spawn: PtySpawn<'child>,
) -> Result<Box<dyn Child + 'child>, SpawnError> {
	match opened {
		Ok(pair) => spawn(program, uninherited, pair),
		Err(error) => {
			tracing::debug!("cannot open a pseudo-terminal, spawning on pipes: {error}");
			spawn_on_pipe_set(&program.clone().on_terminal(false), uninherited)
		}
	}
}

fn spawn_on_pipe_set<'child>(
	program: &Program,
	uninherited: UninheritedEnv,
) -> Result<Box<dyn Child + 'child>, SpawnError> {
	spawn_piped(program, uninherited)
		.map(|spawned| ProcessChild::boxed(spawned, program.captures_quietly()))
}
