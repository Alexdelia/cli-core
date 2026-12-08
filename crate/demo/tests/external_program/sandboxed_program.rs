use std::env;
use std::ffi::OsString;
use std::path::Path;

use assert_cmd::Command;
use proc::Program;

const PROFILE_FILE: &str = "LLVM_PROFILE_FILE";
const TERM: &str = "xterm-256color";

fn sandbox_env(home: &Path) -> Vec<(&'static str, OsString)> {
	let mut setting_list = vec![
		("PATH", env::var_os("PATH").expect("PATH is unset")),
		("HOME", home.into()),
		("TMPDIR", home.into()),
		("TERM", TERM.into()),
		("GIT_CONFIG_GLOBAL", "/dev/null".into()),
		("GIT_CONFIG_NOSYSTEM", "1".into()),
	];
	setting_list.extend(
		env::var_os(PROFILE_FILE)
			.into_iter()
			.map(|profile| (PROFILE_FILE, profile)),
	);
	setting_list
}

pub(crate) fn sandboxed_command(mut command: Command, home: &Path) -> Command {
	let _cleared = command.env_clear();
	for (name, value) in sandbox_env(home) {
		let _set = command.env(name, value);
	}
	command
}

pub(crate) fn sandboxed_program(program: Program, home: &Path) -> Program {
	sandbox_env(home)
		.into_iter()
		.fold(program.env_clear(), |sandboxed, (name, value)| {
			sandboxed.env(name, value)
		})
}
