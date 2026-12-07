use ui::Invocation;
use ui::resource::Command;

use super::EnvSetting;
use super::builder::Program;

pub(super) fn invocation(program: &Program) -> Invocation {
	let env = program
		.child_env_list()
		.iter()
		.map(EnvSetting::recorded)
		.collect();
	Invocation {
		env_cleared: program.clears_env(),
		..Invocation::from_os(program.argv(), program.cwd(), env)
	}
}

pub(super) fn command(program: &Program) -> Command {
	Command {
		argv: program
			.argv()
			.iter()
			.map(|argument| argument.to_string_lossy().into_owned())
			.collect(),
	}
}
