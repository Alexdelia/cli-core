use app::{Context, Exit, fail_with_help};
use ui::{OutputOption, mode};

use crate::{ConfigEnv, ConfigView, warning};

pub(crate) fn show(view: &dyn ConfigView, option: OutputOption, context: Context<'_>) -> Exit {
	let env = context.env;
	let stdio = context.stdio;
	match view.show(env.app, &ConfigEnv::from(env)) {
		Ok(text) => stdio
			.machine()
			.out(&text)
			.map_or(Exit::IoError, |()| Exit::Ok),
		Err(error) => {
			let mode = mode(&option, stdio.terminal(), &env.ui, context.theme);
			fail_with_help(stdio, mode, &warning(&error), Exit::from(&error))
		}
	}
}
