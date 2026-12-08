use std::ffi::OsString;

use app::{Context, Exit, fail_without_cwd, session_run};
use proc::Program;
use ui::{Label, OutputOption, label};

use crate::ExecTarget;
use crate::label_from_program::label_from_program;

#[must_use]
pub fn exec(
	target: &ExecTarget,
	argument_list: &[OsString],
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	let env = context.env;
	match env.cwd.as_ref() {
		Ok(cwd) => {
			target
				.command
				.split_first()
				.map_or(Exit::Usage, |(name, name_argument_list)| {
					let label = target
						.label
						.clone()
						.unwrap_or_else(|| label_from_program(name));
					let program = Program::new(name, cwd).arg_list(name_argument_list);
					run_program(context, argument_list, option, label, program)
				})
		}
		Err(error) => fail_without_cwd(context.stdio, env, option, context.theme, error),
	}
}

fn run_program(
	context: Context<'_>,
	argument_list: &[OsString],
	option: OutputOption,
	label: Label,
	program: Program,
) -> Exit {
	session_run(
		context,
		label!("exec"),
		argument_list,
		option,
		async |session| {
			let command = program.command();
			session
				.run(label, Some(command), program)
				.await
				.map_or_else(
					|error| Exit::from(&error),
					|finished| Exit::from(finished.end),
				)
		},
	)
}
