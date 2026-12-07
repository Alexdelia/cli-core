use crate::program::Program;

#[must_use]
pub const fn terminal_program(program: Program) -> Program {
	program.on_terminal(true)
}
