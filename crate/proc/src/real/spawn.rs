use std::ffi::{OsStr, OsString};
use std::os::fd::OwnedFd;
use std::process::Stdio;

use tokio::process::{Child, Command};

use crate::child_stdin::child_stdin;
use crate::launcher::{SessionLauncher, require_target, usable_launcher};
use crate::program::{Program, UninheritedEnv, argument_list, executable, uninherited_name_list};
use crate::runner::{SpawnError, SpawnErrorKind};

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
	launcher_unless_missing(program, || usable_launcher(uninherited))
		.and_then(|launcher| child_stdin(program, Stdio::null()).map(|stdin| (launcher, stdin)))
		.map_or_else(Err, |(launcher, stdin)| {
			let mut command = recorded_command(program, uninherited, launcher.as_ref());
			let _: &mut Command = command.stdin(stdin).stdout(stdout).stderr(stderr);
			spawn(program, &mut command).map(|process| Spawned {
				in_session: launcher.is_some(),
				process,
			})
		})
}

pub(super) fn launcher_unless_missing(
	program: &Program,
	lookup: impl FnOnce() -> Result<SessionLauncher, SpawnError>,
) -> Result<Option<SessionLauncher>, SpawnError> {
	match require_target(program).and_then(|()| lookup()) {
		Ok(launcher) => Ok(Some(launcher)),
		Err(error) if error.kind == SpawnErrorKind::LauncherMissing => {
			tracing::debug!(
				reason = %error.source,
				"no session launcher, spawning in a process group"
			);
			Ok(None)
		}
		Err(error) => Err(error),
	}
}

pub(super) fn recorded_command(
	program: &Program,
	uninherited: UninheritedEnv,
	launcher: Option<&SessionLauncher>,
) -> Command {
	launcher.map_or_else(
		|| grouped(program, uninherited),
		|known| in_session(program, uninherited, known, false),
	)
}

fn grouped(program: &Program, uninherited: UninheritedEnv) -> Command {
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
	session_command(program, uninherited, || usable_launcher(uninherited))
		.map_or_else(Err, |command| spawn_on(program, command, slave))
		.map(|process| Spawned {
			in_session: true,
			process,
		})
}

pub(super) fn session_command(
	program: &Program,
	uninherited: UninheritedEnv,
	lookup: impl FnOnce() -> Result<SessionLauncher, SpawnError>,
) -> Result<Command, SpawnError> {
	require_target(program)
		.and_then(|()| lookup())
		.map(|launcher| in_session(program, uninherited, &launcher, true))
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
	launcher: &SessionLauncher,
	on_terminal: bool,
) -> Command {
	running(
		launcher.executable().as_os_str(),
		&launcher.argument_list(program, on_terminal),
		program,
		uninherited,
	)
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
