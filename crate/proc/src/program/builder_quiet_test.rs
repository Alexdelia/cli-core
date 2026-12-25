use super::Program;
use crate::program::Wiring;

const LIMIT: u64 = 4096;

#[test]
fn quiet_program_captures_both_streams_and_hides_them() {
	let program = Program::new("rustfmt", "/").capture_quiet(LIMIT);
	assert!(program.captures_quietly());
	assert!(program.captures_stdout());
	assert!(program.captures_stderr_apart());
	assert!(program.hides_stdout());
	assert_eq!(program.quiet_limit(), Some(LIMIT));
}

#[test]
fn program_is_not_quiet_by_default() {
	let program = Program::new("rustfmt", "/").capture_stdout_hidden();
	assert!(!program.captures_quietly());
	assert_eq!(program.quiet_limit(), None);
}

#[test]
fn quiet_program_gets_plain_pipe_set_and_no_pager_whatever_the_terminal() {
	for program in [
		Program::new("git", "/").capture_quiet(LIMIT),
		Program::new("git", "/").passthrough().capture_quiet(LIMIT),
		Program::new("git", "/").capture_quiet(LIMIT).passthrough(),
		Program::new("git", "/").attached().capture_quiet(LIMIT),
		Program::new("git", "/").capture_quiet(LIMIT).attached(),
		Program::new("git", "/")
			.capture_quiet(LIMIT)
			.capture_stdout(),
	] {
		let shown = program.on_terminal(true);
		assert!(!shown.can_pass_through());
		assert!(!shown.is_attached());
		let wired = shown.interactive(true);
		assert_eq!(wired.wiring(), Wiring::Pipe);
		assert_eq!(wired.invocation().env, []);
	}
}
