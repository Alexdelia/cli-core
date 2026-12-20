use super::Program;
use crate::program::Wiring;
use crate::test_support::pager_override::pager_override_list;
use ui::EnvOverride;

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
fn pager_override_comes_after_the_program_env() {
	let program = Program::new("psql", "/")
		.env("PGHOST", "db")
		.on_terminal(true);
	assert_eq!(program.env_list().len(), 1);
	let env = recorded_env(&program);
	assert_eq!(env[0].name, "PGHOST");
	assert_eq!(env[1..], pager_override_list());
}
