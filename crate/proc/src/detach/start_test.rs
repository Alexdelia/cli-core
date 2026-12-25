use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::executable_lookup::launcher_on;
use super::start::{detach, detach_with, launch_command};
use crate::program::{Program, UninheritedEnv};
use crate::runner::SpawnErrorKind;
use crate::test_support::env_fate::{EnvFate, VALUE, env_fate};

const LAUNCHER: &str = "setsid";
const NAME: &str = "DEMO_SECRET";

fn demo_list() -> UninheritedEnv {
	UninheritedEnv::new(&[NAME])
}

#[test]
fn detached_child_never_inherits_an_uninherited_name() {
	let command = launch_command(Path::new(LAUNCHER), &Program::new("env", "/"), demo_list());
	assert_eq!(env_fate(&command, NAME), EnvFate::Removed);
}

#[test]
fn detached_child_never_inherits_a_removed_name() {
	let program = Program::new("env", "/").env_remove(NAME);
	let command = launch_command(Path::new(LAUNCHER), &program, UninheritedEnv::NONE);
	assert_eq!(env_fate(&command, NAME), EnvFate::Removed);
}

#[test]
fn detached_program_setting_an_uninherited_name_keeps_it() {
	let program = Program::new("env", "/").secret_env(NAME, VALUE);
	let command = launch_command(Path::new(LAUNCHER), &program, demo_list());
	assert_eq!(env_fate(&command, NAME), EnvFate::Set(VALUE.into()));
}

#[test]
fn none_removes_nothing_from_a_detached_child() {
	let command = launch_command(
		Path::new(LAUNCHER),
		&Program::new("env", "/"),
		UninheritedEnv::NONE,
	);
	assert_eq!(env_fate(&command, NAME), EnvFate::Inherited);
}

#[test]
fn detaching_a_missing_program_is_refused() {
	let error = detach_with(
		Ok(PathBuf::from("/demo/launcher")),
		&Program::new("demo-no-such-program", "/"),
		UninheritedEnv::NONE,
	)
	.unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::NotFound);
}

#[test]
fn detach_refuses_a_missing_program_whether_or_not_the_launcher_is_installed() {
	let error = detach(
		&Program::new("demo-no-such-program", "/"),
		UninheritedEnv::NONE,
	)
	.unwrap_err();
	assert!(matches!(
		error.kind,
		SpawnErrorKind::NotFound | SpawnErrorKind::LauncherMissing
	));
}

#[test]
fn detaching_without_a_launcher_is_refused() {
	let lookup = launcher_on(OsStr::new("/demo-no-such-directory"));
	let error = detach_with(lookup, &Program::new("env", "/"), UninheritedEnv::NONE).unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::LauncherMissing);
}
