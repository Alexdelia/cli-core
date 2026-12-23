use proc::Program;

pub(crate) fn argument_list(program: &Program) -> Vec<String> {
	program
		.argv()
		.iter()
		.map(|argument| argument.to_string_lossy().into_owned())
		.collect()
}
