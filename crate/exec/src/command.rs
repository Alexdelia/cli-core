use std::ffi::OsString;

use app::{Context, Environment, Exit, fail, fail_without_cwd, session_run};
use proc::Program;
use ui::{Label, OutputOption, Stdio, Theme, label, mode, prose};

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
	match (env.cwd.as_ref(), target.command.split_first()) {
		(Ok(cwd), Some((name, name_argument_list))) => {
			let label = target
				.label
				.clone()
				.unwrap_or_else(|| label_from_program(name));
			let program = Program::new(name, cwd).arg_list(name_argument_list);
			run_program(context, argument_list, option, label, program)
		}
		(Ok(_), None) => fail_without_command(context.stdio, env, option, context.theme),
		(Err(error), _) => fail_without_cwd(context.stdio, env, option, context.theme, error),
	}
}

fn fail_without_command(
	stdio: &mut Stdio,
	env: &Environment,
	option: OutputOption,
	theme: &'static Theme,
) -> Exit {
	let mode = mode(&option, stdio.terminal(), &env.ui, theme);
	fail(stdio, mode, &prose!("no command to run"), Exit::Usage)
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
