use super::Program;
use crate::program::{EnvSetting, InterruptScope, Wiring};
use std::ffi::OsString;
use std::ops::RangeInclusive;
use std::path::Path;
use ui::resource::Command;
use ui::{EnvOverride, Invocation};

#[test]
fn program_invocation_hides_secret_value() {
	let program = Program::new("deploy", "/work")
		.env("REGION", "eu")
		.secret_env("TOKEN", "hunter2");
	assert_eq!(
		program.invocation(),
		Invocation {
			argv: vec!["deploy".to_owned()],
			cwd: "/work".to_owned(),
			env: vec![
				EnvOverride {
					name: "REGION".to_owned(),
					value: Some("eu".to_owned()),
				},
				EnvOverride {
					name: "TOKEN".to_owned(),
					value: None,
				},
			],
			env_cleared: false,
		}
	);
}

#[test]
fn program_keeps_what_it_was_given() {
	let program = Program::new("git", "/repo")
		.arg("commit")
		.arg_list(["--message", "x"])
		.secret_env("TOKEN", "hunter2")
		.capture_stdout()
		.accept_exit(1);
	assert_eq!(program.argv(), ["git", "commit", "--message", "x"]);
	assert_eq!(
		program.accepted_exit_list(),
		[RangeInclusive::new(1_i32, 1_i32)]
	);
	assert_eq!(program.cwd(), Path::new("/repo"));
	assert_eq!(
		program.env_list(),
		[EnvSetting {
			name: OsString::from("TOKEN"),
			value: OsString::from("hunter2"),
			secret: true,
		}]
	);
	assert!(program.captures_stdout());
}

#[test]
fn prefixed_program_runs_its_argv_under_the_prefix_and_keeps_the_rest() {
	let program = Program::new("python3", "/w")
		.arg("init.py")
		.env("A", "1")
		.env_clear()
		.capture_stdout()
		.accept_exit(2)
		.prefixed(["strace", "--"]);
	assert_eq!(program.argv(), ["strace", "--", "python3", "init.py"]);
	assert_eq!(program.cwd(), Path::new("/w"));
	assert_eq!(program.env_list().len(), 1);
	assert!(program.clears_env());
	assert!(program.captures_stdout());
	assert_eq!(
		program.accepted_exit_list(),
		[RangeInclusive::new(2_i32, 2_i32)]
	);
}

#[test]
fn command_is_the_program_argv() {
	let program = Program::new("cargo", "/").arg_list(["build", "-p", "api"]);
	assert_eq!(
		program.command(),
		Command::from(&["cargo", "build", "-p", "api"][..])
	);
}

#[test]
fn capturing_stderr_apart_leaves_stdout_capture_alone() {
	let apart = Program::new("rustfmt", "/w").capture_stderr_apart();
	assert!(!apart.captures_stdout());
	assert!(apart.captures_stderr_apart());
	assert!(!Program::new("rustfmt", "/w").captures_stderr_apart());
}

#[test]
fn program_keeps_an_accepted_exit_range() {
	let program = Program::new("docker", "/").accept_exit_range(1_i32..=255_i32);
	assert_eq!(
		program.accepted_exit_list(),
		[RangeInclusive::new(1_i32, 255_i32)]
	);
}

#[test]
fn program_defaults_to_pipe_set() {
	let program = Program::new("ls", "/");
	assert_eq!(program.wiring(), Wiring::Pipe);
	assert!(!program.is_attached());
	assert!(!program.captures_stdout());
	assert!(!program.hides_stdout());
	assert_eq!(program.accepted_exit_list(), []);
}

#[test]
fn program_hidden_capture_also_captures() {
	let program = Program::new("cargo", "/").capture_stdout_hidden();
	assert!(program.captures_stdout());
	assert!(program.hides_stdout());
}

#[test]
fn program_inherits_env_and_interrupts_its_group_by_default() {
	let program = Program::new("api", "/");
	assert!(!program.clears_env());
	assert!(!program.interrupts_leader());
	assert!(!program.invocation().env_cleared);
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
			EnvOverride {
				name: "A".to_owned(),
				value: Some("1".to_owned()),
			},
			EnvOverride {
				name: "TOKEN".to_owned(),
				value: None,
			},
		]
	);
}

#[test]
fn leader_interrupting_program_says_so() {
	let program = Program::new("python3", "/").interrupt_leader();
	assert!(program.interrupts_leader());
	assert!(!program.interrupts_leader_child());
}

#[test]
fn leader_child_interrupting_program_says_so() {
	let program = Program::new("strace", "/").interrupt_leader_child();
	assert!(program.interrupts_leader_child());
	assert!(!program.interrupts_leader());
	assert_eq!(program.interrupt_scope(), InterruptScope::LeaderChild);
}
