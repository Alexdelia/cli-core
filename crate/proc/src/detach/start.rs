use std::process::Stdio;

use tokio::process::Command;

use super::launched::Launched;
use crate::child_stdin::child_stdin;
use crate::launcher::{SessionLauncher, require_target, usable_launcher};
use crate::program::{Program, UninheritedEnv, uninherited_name_list};
use crate::runner::SpawnError;

pub fn detach(program: &Program, uninherited: UninheritedEnv) -> Result<Launched, SpawnError> {
	detach_with(|| usable_launcher(uninherited), program, uninherited)
}

pub(super) fn detach_with(
	lookup: impl FnOnce() -> Result<SessionLauncher, SpawnError>,
	program: &Program,
	uninherited: UninheritedEnv,
) -> Result<Launched, SpawnError> {
	require_target(program)
		.and_then(|()| lookup())
		.and_then(|launcher| child_stdin(program, Stdio::null()).map(|stdin| (launcher, stdin)))
		.map_or_else(Err, |(launcher, stdin)| {
			launch_command(&launcher, program, uninherited)
				.stdin(stdin)
				.as_std_mut()
				.spawn()
				.map(Launched::of)
				.map_err(SpawnError::from_io)
		})
}

pub(super) fn launch_command(
	launcher: &SessionLauncher,
	program: &Program,
	uninherited: UninheritedEnv,
) -> Command {
	let mut command = Command::new(launcher.executable());
	for name in uninherited_name_list(uninherited, program) {
		let _: &mut Command = command.env_remove(name);
	}
	for name in program.child_env().removed_list() {
		let _: &mut Command = command.env_remove(name);
	}
	let _: &mut Command = command
		.args(launcher.argument_list(program, false))
		.current_dir(program.cwd())
		.envs(
			program
				.env_list()
				.iter()
				.map(|setting| (&setting.name, &setting.value)),
		)
		.stdout(Stdio::null())
		.stderr(Stdio::null());
	command
}
