use crate::program::Program;

pub(crate) fn program(argv: &[&str]) -> Program {
	Program::new(argv[0], "/").arg_list(&argv[1..])
}
