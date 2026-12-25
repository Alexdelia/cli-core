use ui::Invocation;

use super::EnvSetting;
use super::builder::Program;

pub(super) fn invocation(program: &Program) -> Invocation {
	let env = program
		.child_env()
		.list(program.wiring())
		.iter()
		.map(EnvSetting::recorded)
		.collect();
	let env_removed = program
		.child_env()
		.removed_list()
		.iter()
		.map(|name| name.to_string_lossy().into_owned())
		.collect();
	Invocation {
		env_cleared: program.clears_env(),
		env_removed,
		..Invocation::from_os(program.argv(), program.cwd(), env)
	}
}
