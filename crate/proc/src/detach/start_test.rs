use std::io;
use std::path::PathBuf;

use super::start::{detach, detach_with, launch_command};
use crate::launcher::SessionLauncher;
use crate::program::{Program, UninheritedEnv};
use crate::runner::{SpawnError, SpawnErrorKind};
use crate::test_support::env_fate::{EnvFate, VALUE, env_fate};

const NAME: &str = "DEMO_SECRET";

fn demo_list() -> UninheritedEnv {
	UninheritedEnv::new(&[NAME])
}

fn launcher() -> SessionLauncher {
	SessionLauncher::setsid(PathBuf::from("/demo/launcher"))
}

fn missing_launcher() -> Result<SessionLauncher, SpawnError> {
	Err(SpawnError {
		kind: SpawnErrorKind::LauncherMissing,
		source: io::Error::from(io::ErrorKind::NotFound),
	})
}

#[test]
fn detached_child_never_inherits_an_uninherited_name() {
	let command = launch_command(&launcher(), &Program::new("env", "/"), demo_list());
	assert_eq!(env_fate(&command, NAME), EnvFate::Removed);
}

#[test]
fn detached_child_never_inherits_a_removed_name() {
	let program = Program::new("env", "/").env_remove(NAME);
	let command = launch_command(&launcher(), &program, UninheritedEnv::NONE);
	assert_eq!(env_fate(&command, NAME), EnvFate::Removed);
}

#[test]
fn detached_program_setting_an_uninherited_name_keeps_it() {
	let program = Program::new("env", "/").secret_env(NAME, VALUE);
	let command = launch_command(&launcher(), &program, demo_list());
	assert_eq!(env_fate(&command, NAME), EnvFate::Set(VALUE.into()));
}

#[test]
fn none_removes_nothing_from_a_detached_child() {
	let command = launch_command(&launcher(), &Program::new("env", "/"), UninheritedEnv::NONE);
	assert_eq!(env_fate(&command, NAME), EnvFate::Inherited);
}

#[test]
fn detached_program_comes_after_the_end_of_options() {
	let program = Program::new("env", "/").arg("one");
	let command = launch_command(&launcher(), &program, UninheritedEnv::NONE);
	assert_eq!(command.as_std().get_program(), "/demo/launcher");
	let argument_list: Vec<_> = command.as_std().get_args().collect();
	assert_eq!(argument_list, ["--wait", "--", "env", "one"]);
}

#[test]
fn detaching_a_missing_program_is_refused_before_the_launcher() {
	let program = Program::new("demo-no-such-program", "/");
	let by_lookup = detach_with(missing_launcher, &program, UninheritedEnv::NONE).unwrap_err();
	assert_eq!(by_lookup.kind, SpawnErrorKind::NotFound);
	let by_system = detach(&program, UninheritedEnv::NONE).unwrap_err();
	assert_eq!(by_system.kind, SpawnErrorKind::NotFound);
}

#[test]
fn detaching_without_a_launcher_is_refused() {
	let program = Program::new("env", "/");
	let error = detach_with(missing_launcher, &program, UninheritedEnv::NONE).unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::LauncherMissing);
}
