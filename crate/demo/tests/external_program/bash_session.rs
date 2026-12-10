use std::env;
use std::path::Path;

use assert_cmd::Command;

use crate::scratch::{Scratch, text};

const BASH_COMPLETION_VAR: &str = "DEMO_BASH_COMPLETION";
const COMPLETE_ALIAS_VAR: &str = "DEMO_COMPLETE_ALIAS";

fn required_env(name: &str) -> String {
	env::var(name).unwrap_or_else(|_| {
		panic!("{name} must be set: run the tests from the nix devshell or the nix checks")
	})
}

pub(crate) fn bash_session(scratch: &Scratch, script: &str) -> Command {
	let binary_dir = Path::new(env!("CARGO_BIN_EXE_demo")).parent().unwrap();
	let path = env::var("PATH").expect("PATH is unset");
	let mut command = scratch.bash_with(script, &required_env(COMPLETE_ALIAS_VAR));
	let _configured = command.env("PATH", format!("{}:{path}", binary_dir.display()));
	command
}

pub(crate) fn completed(scratch: &Scratch, script: &str, typed: &str) -> String {
	let assert = bash_session(scratch, script)
		.arg(required_env(BASH_COMPLETION_VAR))
		.arg(typed)
		.assert()
		.success();
	text(&assert.get_output().stdout)
}
