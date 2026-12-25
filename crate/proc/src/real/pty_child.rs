use std::process::Stdio;

use tokio::process::ChildStdout;
use ui::Stream;

use super::output_reader::OutputReader;
use super::process_child::ProcessChild;
use super::pty_master::PtyMaster;
use super::pty_pair::PtyPair;
use super::spawn::{Spawned, spawn_with};
use crate::program::{Program, UninheritedEnv};
use crate::runner::{Child, SpawnError};

pub(super) fn spawn_pty<'child>(
	program: &Program,
	uninherited: UninheritedEnv,
	pair: PtyPair,
) -> Result<Box<dyn Child + 'child>, SpawnError> {
	let (master, slave) = pair.into_parts();
	slave
		.try_clone()
		.map_err(SpawnError::other)
		.and_then(|stdout| {
			spawn_with(
				program,
				uninherited,
				Stdio::from(stdout),
				Stdio::from(slave),
			)
		})
		.map(|spawned| pty_child(spawned, master))
}

pub(super) fn spawn_stderr_pty<'child>(
	program: &Program,
	uninherited: UninheritedEnv,
	pair: PtyPair,
) -> Result<Box<dyn Child + 'child>, SpawnError> {
	let (master, slave) = pair.into_parts();
	spawn_with(program, uninherited, Stdio::piped(), Stdio::from(slave))
		.map(|spawned| stderr_pty_child(spawned, master))
}

fn pty_child<'child>(spawned: Spawned, master: PtyMaster) -> Box<dyn Child + 'child> {
	let output = OutputReader::new(master, Stream::Stdout);
	ProcessChild::<PtyMaster, PtyMaster>::boxed_with(spawned, Some(output), None)
}

fn stderr_pty_child<'child>(mut spawned: Spawned, master: PtyMaster) -> Box<dyn Child + 'child> {
	let stdout = spawned
		.process
		.stdout
		.take()
		.map(|pipe| OutputReader::new(pipe, Stream::Stdout));
	let stderr = OutputReader::new(master, Stream::Stderr);
	ProcessChild::<ChildStdout, PtyMaster>::boxed_with(spawned, stdout, Some(stderr))
}
