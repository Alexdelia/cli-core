use super::terminal_program::terminal_program;
use crate::program::{Program, Wiring};

#[test]
fn terminal_program_runs_on_a_pty() {
	let program = terminal_program(Program::new("demo", "/"));
	assert_eq!(program.wiring(), Wiring::Pty);
}
