use std::ffi::OsString;
use std::ops::RangeInclusive;
use std::path::Path;

use ui::resource::Command;
use ui::{EnvOverride, Invocation};

use super::Program;
use crate::program::{EnvSetting, InterruptScope, Wiring};
use crate::test_support::pager_override::pager_override_list;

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
fn capturing_stderr_also_captures_stdout() {
	let plain = Program::new("flutter", "/w").capture_stdout();
	assert!(plain.captures_stdout());
	assert!(!plain.captures_stderr());
	let merged = Program::new("flutter", "/w").capture_stderr();
	assert!(merged.captures_stdout());
	assert!(merged.captures_stderr());
	assert_eq!(merged.on_terminal(true).wiring(), Wiring::StderrPty);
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

fn recorded_env(program: &Program) -> Vec<EnvOverride> {
	program.invocation().env
}

#[test]
fn display_program_on_a_terminal_uses_one_pty() {
	let program = Program::new("git", "/repo").arg("log").on_terminal(true);
	assert_eq!(program.wiring(), Wiring::Pty);
	assert_eq!(recorded_env(&program), pager_override_list());
}

#[test]
fn captured_program_on_a_terminal_puts_stderr_alone_on_a_pty() {
	for program in [
		Program::new("cargo", "/").capture_stdout(),
		Program::new("cargo", "/").capture_stdout_hidden(),
	] {
		let wired = program.on_terminal(true);
		assert_eq!(wired.wiring(), Wiring::StderrPty);
		assert_eq!(recorded_env(&wired), pager_override_list());
	}
}

#[test]
fn program_off_a_terminal_uses_pipe_set_without_pager_override() {
	for program in [
		Program::new("git", "/").env("REGION", "eu"),
		Program::new("git", "/")
			.env("REGION", "eu")
			.capture_stdout(),
		Program::new("git", "/")
			.env("REGION", "eu")
			.on_terminal(true),
	] {
		let wired = program.on_terminal(false);
		assert_eq!(wired.wiring(), Wiring::Pipe);
		assert_eq!(
			recorded_env(&wired),
			[EnvOverride {
				name: "REGION".to_owned(),
				value: Some("eu".to_owned()),
			}]
		);
	}
}

#[test]
fn attached_program_gets_no_pager_override() {
	let attached = Program::new("git", "/")
		.capture_stdout()
		.attached()
		.on_terminal(true);
	assert_eq!(attached.wiring(), Wiring::Attached);
	assert!(attached.is_attached());
	assert_eq!(recorded_env(&attached), Vec::<EnvOverride>::new());
}

#[test]
fn passthrough_program_on_an_interactive_terminal_passes_through() {
	let program = Program::new("npm", "/")
		.passthrough()
		.on_terminal(true)
		.interactive(true);
	assert_eq!(program.wiring(), Wiring::Passthrough);
	assert_eq!(recorded_env(&program), Vec::<EnvOverride>::new());
}

#[test]
fn passthrough_program_off_an_interactive_terminal_falls_back() {
	let passthrough = Program::new("npm", "/").passthrough();
	assert_eq!(
		passthrough
			.clone()
			.on_terminal(true)
			.interactive(false)
			.wiring(),
		Wiring::Pty
	);
	assert_eq!(
		passthrough
			.clone()
			.on_terminal(false)
			.interactive(false)
			.wiring(),
		Wiring::Pipe
	);
	assert_eq!(
		passthrough.on_terminal(false).interactive(true).wiring(),
		Wiring::Pipe
	);
	assert_eq!(
		Program::new("npm", "/")
			.on_terminal(true)
			.interactive(true)
			.wiring(),
		Wiring::Pty
	);
}

#[test]
fn passthrough_needs_a_terminal_screen() {
	let passthrough = Program::new("npm", "/").passthrough();
	assert!(passthrough.clone().on_terminal(true).can_pass_through());
	assert!(!passthrough.on_terminal(false).can_pass_through());
	assert!(
		!Program::new("npm", "/")
			.on_terminal(true)
			.can_pass_through()
	);
}

#[test]
fn hidden_stdout_never_passes_through() {
	for program in [
		Program::new("vault", "/")
			.capture_stdout_hidden()
			.passthrough(),
		Program::new("vault", "/")
			.passthrough()
			.capture_stdout_hidden(),
	] {
		let shown = program.on_terminal(true);
		assert!(!shown.can_pass_through());
		let wired = shown.interactive(true);
		assert_eq!(wired.wiring(), Wiring::StderrPty);
	}
	let attached = Program::new("vault", "/")
		.attached()
		.capture_stdout_hidden();
	assert!(attached.is_attached());
}

#[test]
fn last_of_attached_and_passthrough_wins() {
	let attached = Program::new("git", "/")
		.passthrough()
		.attached()
		.interactive(true);
	assert_eq!(attached.wiring(), Wiring::Attached);
	let passthrough = Program::new("git", "/")
		.attached()
		.passthrough()
		.on_terminal(true)
		.interactive(true);
	assert_eq!(passthrough.wiring(), Wiring::Passthrough);
	assert!(!passthrough.is_attached());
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

#[test]
fn pager_override_comes_after_the_program_env() {
	let program = Program::new("psql", "/")
		.env("PGHOST", "db")
		.on_terminal(true);
	assert_eq!(program.env_list().len(), 1);
	let env = recorded_env(&program);
	assert_eq!(env[0].name, "PGHOST");
	assert_eq!(env[1..], pager_override_list());
}
