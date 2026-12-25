use super::Program;
use crate::program::Wiring;

#[test]
fn program_reads_no_byte_by_default() {
	assert_eq!(Program::new("cat", "/").stdin_byte_list(), None);
}

#[test]
fn last_stdin_bytes_win() {
	let program = Program::new("cat", "/")
		.stdin_bytes("first")
		.stdin_bytes(b"last".as_slice());
	assert_eq!(program.stdin_byte_list(), Some(b"last".as_slice()));
}

#[test]
fn stdin_bytes_stay_out_of_the_invocation_and_debug() {
	let program = Program::new("cat", "/").stdin_bytes("hunter2");
	assert_eq!(program.invocation(), Program::new("cat", "/").invocation());
	assert!(!format!("{program:?}").contains("hunter2"));
}

#[test]
fn program_with_stdin_bytes_never_passes_through() {
	for program in [
		Program::new("psql", "/")
			.stdin_bytes("select 1")
			.passthrough(),
		Program::new("psql", "/")
			.passthrough()
			.stdin_bytes("select 1"),
	] {
		let shown = program.on_terminal(true);
		assert!(!shown.can_pass_through());
		assert_eq!(shown.interactive(true).wiring(), Wiring::Pty);
	}
	assert!(
		Program::new("psql", "/")
			.attached()
			.stdin_bytes("select 1")
			.is_attached()
	);
}
