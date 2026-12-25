use std::ffi::OsString;

use super::Program;
use ui::EnvOverride;

fn shown(name: &str, value: &str) -> EnvOverride {
	EnvOverride {
		name: name.to_owned(),
		value: Some(value.to_owned()),
	}
}

#[test]
fn program_inherits_its_env_by_default() {
	let program = Program::new("api", "/");
	assert!(!program.clears_env());
	assert_eq!(program.child_env().removed_list(), Vec::<OsString>::new());
	let invocation = program.invocation();
	assert!(!invocation.env_cleared);
	assert_eq!(invocation.env_removed, Vec::<String>::new());
}

#[test]
fn env_cleared_program_records_it_and_keeps_its_env() {
	let program = Program::new("api", "/")
		.env_clear()
		.env("A", "1")
		.secret_env("TOKEN", "hunter2");
	assert!(program.clears_env());
	let invocation = program.invocation();
	assert!(invocation.env_cleared);
	assert_eq!(
		invocation.env,
		[
			shown("A", "1"),
			EnvOverride {
				name: "TOKEN".to_owned(),
				value: None,
			},
		]
	);
}

#[test]
fn removed_env_is_recorded_once_and_drops_an_earlier_value() {
	let program = Program::new("git", "/")
		.env("GIT_DIR", "/old")
		.env("REGION", "eu")
		.env_remove("GIT_DIR")
		.env_remove("GIT_WORK_TREE")
		.env_remove("GIT_DIR");
	assert_eq!(
		program.child_env().removed_list(),
		["GIT_WORK_TREE", "GIT_DIR"].map(OsString::from)
	);
	let invocation = program.invocation();
	assert_eq!(invocation.env, [shown("REGION", "eu")]);
	assert_eq!(invocation.env_removed, ["GIT_WORK_TREE", "GIT_DIR"]);
}

#[test]
fn env_set_after_its_removal_wins() {
	for program in [
		Program::new("git", "/")
			.env_remove("GIT_DIR")
			.env("GIT_DIR", "/new"),
		Program::new("git", "/")
			.env_remove("GIT_DIR")
			.secret_env("GIT_DIR", "/new"),
	] {
		assert_eq!(program.child_env().removed_list(), Vec::<OsString>::new());
		assert_eq!(program.env_list().len(), 1);
		assert_eq!(program.env_list()[0].value, OsString::from("/new"));
	}
}
