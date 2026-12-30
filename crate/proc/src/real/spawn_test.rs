use std::io;
use std::path::PathBuf;

use super::pty_pair::{OutputProcessing, PtyPair};
use super::spawn::{
	command, launcher_unless_missing, recorded_command, session_command, spawn_in_session,
	spawn_piped,
};
use crate::launcher::SessionLauncher;
use crate::program::{Program, UninheritedEnv};
use crate::runner::{SpawnError, SpawnErrorKind};
use crate::test_support::env_fate::{EnvFate, VALUE, env_fate};
use crate::test_support::trace_recorder::recorded_under_trace;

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
fn child_never_inherits_an_uninherited_name() {
	for program in [
		Program::new("env", "/"),
		Program::new("env", "/").env("OTHER", "1"),
	] {
		assert_eq!(
			env_fate(&command(&program, demo_list()), NAME),
			EnvFate::Removed
		);
	}
}

#[test]
fn program_setting_an_uninherited_name_keeps_it() {
	for program in [
		Program::new("env", "/").env(NAME, VALUE),
		Program::new("env", "/").secret_env(NAME, VALUE),
	] {
		assert_eq!(
			env_fate(&command(&program, demo_list()), NAME),
			EnvFate::Set(VALUE.into())
		);
	}
}

#[test]
fn none_removes_nothing_from_a_child() {
	let program = Program::new("env", "/");
	assert_eq!(
		env_fate(&command(&program, UninheritedEnv::NONE), NAME),
		EnvFate::Inherited
	);
}

#[test]
fn child_through_the_session_launcher_never_inherits_an_uninherited_name() {
	let program = Program::new("env", "/");
	let piped = recorded_command(&program, demo_list(), Some(&launcher()));
	assert_eq!(env_fate(&piped, NAME), EnvFate::Removed);
	let on_terminal = session_command(&program, demo_list(), || Ok(launcher())).unwrap();
	assert_eq!(env_fate(&on_terminal, NAME), EnvFate::Removed);
}

#[test]
fn child_in_a_process_group_never_inherits_an_uninherited_name() {
	let program = Program::new("env", "/");
	let grouped = recorded_command(&program, demo_list(), None);
	assert_eq!(env_fate(&grouped, NAME), EnvFate::Removed);
	assert_eq!(grouped.as_std().get_program(), "env");
}

#[test]
fn missing_launcher_spawns_in_a_process_group_and_says_why() {
	let message_list = recorded_under_trace(|| {
		let program = Program::new("env", "/");
		let launcher = launcher_unless_missing(&program, missing_launcher).unwrap();
		assert_eq!(launcher, None);
	});
	assert_eq!(
		message_list,
		["no session launcher, spawning in a process group reason=entity not found"]
	);
}

#[test]
fn launcher_that_could_not_be_asked_refuses_the_spawn() {
	let error = launcher_unless_missing(&Program::new("env", "/"), || {
		Err(SpawnError::other(io::ErrorKind::WouldBlock.into()))
	})
	.unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::Other);
	assert_eq!(error.source.kind(), io::ErrorKind::WouldBlock);
}

#[test]
fn launcher_wraps_the_program_after_the_end_of_options() {
	let program = Program::new("env", "/").arg("one");
	let launched = recorded_command(&program, UninheritedEnv::NONE, Some(&launcher()));
	let std_command = launched.as_std();
	assert_eq!(std_command.get_program(), "/demo/launcher");
	let argument_list: Vec<_> = std_command.get_args().collect();
	assert_eq!(argument_list, ["--wait", "--", "env", "one"]);
}

#[test]
fn terminal_launcher_takes_the_controlling_terminal() {
	let program = Program::new("env", "/");
	let launched = session_command(&program, UninheritedEnv::NONE, || Ok(launcher())).unwrap();
	let argument_list: Vec<_> = launched.as_std().get_args().collect();
	assert_eq!(argument_list, ["--ctty", "--wait", "--", "env"]);
}

#[test]
fn missing_launcher_refuses_a_terminal_session() {
	let program = Program::new("env", "/");
	let error = session_command(&program, UninheritedEnv::NONE, missing_launcher).unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::LauncherMissing);
}

#[test]
fn missing_target_is_refused_before_the_launcher() {
	let program = Program::new("demo-no-such-program", "/");
	let on_terminal =
		session_command(&program, UninheritedEnv::NONE, missing_launcher).unwrap_err();
	assert_eq!(on_terminal.kind, SpawnErrorKind::NotFound);
	let piped = launcher_unless_missing(&program, missing_launcher).unwrap_err();
	assert_eq!(piped.kind, SpawnErrorKind::NotFound);
}

#[test]
fn piped_spawn_of_a_missing_program_is_refused() {
	let error = spawn_piped(
		&Program::new("demo-no-such-program", "/"),
		UninheritedEnv::NONE,
	)
	.unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::NotFound);
}

#[tokio::test]
async fn session_spawn_of_a_missing_program_is_refused() {
	let (_master, slave) = PtyPair::open(None, OutputProcessing::Off)
		.unwrap()
		.into_parts();
	let error = spawn_in_session(
		&Program::new("demo-no-such-program", "/"),
		UninheritedEnv::NONE,
		slave,
	)
	.unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::NotFound);
}
