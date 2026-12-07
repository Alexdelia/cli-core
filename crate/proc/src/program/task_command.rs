use ui::resource::Command;

use super::builder::Program;

pub(super) fn command(program: &Program) -> Command {
	Command {
		argv: program
			.argv()
			.iter()
			.map(|argument| argument.to_string_lossy().into_owned())
			.collect(),
	}
}
