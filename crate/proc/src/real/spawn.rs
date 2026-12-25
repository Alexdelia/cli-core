use std::ffi::{OsStr, OsString};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::{Child, Command};

use crate::child_stdin::child_stdin;
use crate::detach::{launcher, require_target};
use crate::program::{Program, UninheritedEnv, argument_list, executable, uninherited_name_list};
use crate::runner::SpawnError;

const TERMINAL_SESSION_ARGUMENT_LIST: [&str; 2] = ["--ctty", "--wait"];
const SESSION_ARGUMENT_LIST: [&str; 1] = ["--wait"];
const END_OF_OPTION_LIST: &str = "--";

#[derive(Debug)]
pub(super) struct Spawned {
	pub in_session: bool,
	pub process: Child,
}

pub(super) fn spawn_piped(
	program: &Program,
	uninherited: UninheritedEnv,
) -> Result<Spawned, SpawnError> {
	spawn_with(program, uninherited, Stdio::piped(), Stdio::piped())
}

pub(super) fn spawn_with(
	program: &Program,
	uninherited: UninheritedEnv,
	stdout: Stdio,
	stderr: Stdio,
) -> Result<Spawned, SpawnError> {
	let lookup = launcher();
	let in_session = lookup.is_ok();
	recorded_command(program, uninherited, lookup)
		.and_then(|command| child_stdin(program, Stdio::null()).map(|stdin| (command, stdin)))
		.map_or_else(Err, |(mut command, stdin)| {
			let _: &mut Command = command.stdin(stdin).stdout(stdout).stderr(stderr);
			spawn(program, &mut command)
		})
		.map(|process| Spawned {
			in_session,
			process,
		})
}

pub(super) fn recorded_command(
	program: &Program,
	uninherited: UninheritedEnv,
	lookup: Result<PathBuf, SpawnError>,
) -> Result<Command, SpawnError> {
	lookup.map_or_else(
		|_| Ok(grouped(program, uninherited)),
		|path| {
			require_target(program)
				.map(|()| in_session(program, uninherited, &path, &SESSION_ARGUMENT_LIST))
		},
	)
}

fn grouped(program: &Program, uninherited: UninheritedEnv) -> Command {
	tracing::debug!("no session launcher, spawning in a process group");
	let mut command = command(program, uninherited);
	let _unused = command.process_group(0);
	command
}

pub(super) fn spawn_attached(
	program: &Program,
	uninherited: UninheritedEnv,
) -> Result<Child, SpawnError> {
	child_stdin(program, Stdio::inherit()).map_or_else(Err, |stdin| {
		let mut command = command(program, uninherited);
		let _: &mut Command = command
			.stdin(stdin)
			.stdout(Stdio::inherit())
			.stderr(Stdio::inherit());
		spawn(program, &mut command)
	})
}

pub(super) fn spawn_in_session(
	program: &Program,
	uninherited: UninheritedEnv,
	slave: OwnedFd,
) -> Result<Spawned, SpawnError> {
	session_command(program, uninherited, launcher())
		.map_or_else(Err, |command| spawn_on(program, command, slave))
		.map(|process| Spawned {
			in_session: true,
			process,
		})
}

pub(super) fn session_command(
	program: &Program,
	uninherited: UninheritedEnv,
	lookup: Result<PathBuf, SpawnError>,
) -> Result<Command, SpawnError> {
	require_target(program)
		.and(lookup)
		.map(|path| in_session(program, uninherited, &path, &TERMINAL_SESSION_ARGUMENT_LIST))
}

fn spawn_on(program: &Program, mut command: Command, slave: OwnedFd) -> Result<Child, SpawnError> {
	slave
		.try_clone()
		.and_then(|stdin| slave.try_clone().map(|stdout| (stdin, stdout)))
		.map_err(SpawnError::other)
		.map_or_else(Err, |(stdin, stdout)| {
			let _: &mut Command = command.stdin(stdin).stdout(stdout).stderr(slave);
			spawn(program, &mut command)
		})
}

fn in_session(
	program: &Program,
	uninherited: UninheritedEnv,
	launcher_path: &Path,
	argument_list_before: &[&str],
) -> Command {
	let mut command = running(launcher_path.as_os_str(), &[], program, uninherited);
	let _: &mut Command = command
		.args(argument_list_before)
		.arg(END_OF_OPTION_LIST)
		.args(program.argv());
	command
}

pub(super) fn command(program: &Program, uninherited: UninheritedEnv) -> Command {
	running(
		executable(program),
		argument_list(program),
		program,
		uninherited,
	)
}

fn running(
	executable: &OsStr,
	argument_list: &[OsString],
	program: &Program,
	uninherited: UninheritedEnv,
) -> Command {
	let mut command = Command::new(executable);
	if program.clears_env() {
		let _unused = command.env_clear();
	}
	for name in uninherited_name_list(uninherited, program) {
		let _: &mut Command = command.env_remove(name);
	}
	for name in program.child_env().removed_list() {
		let _: &mut Command = command.env_remove(name);
	}
	let _: &mut Command = command
		.kill_on_drop(true)
		.args(argument_list)
		.current_dir(program.cwd())
		.envs(
			program
				.child_env()
				.list(program.wiring())
				.into_iter()
				.map(|setting| (setting.name, setting.value)),
		);
	command
}

fn spawn(program: &Program, command: &mut Command) -> Result<Child, SpawnError> {
	command
		.spawn()
		.map_err(SpawnError::from_io)
		.inspect(|child| tracing::debug!(argv = ?program.argv(), pid = child.id(), "spawned"))
}
