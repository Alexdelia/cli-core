use clap::{Args as _, CommandFactory};

use crate::{AppId, Augment, OutputArg};

const MAX_HELP_WIDTH: usize = 100;

#[must_use]
pub fn command<C>(app: AppId, augment: Augment) -> clap::Command
where
	C: CommandFactory,
{
	let command = OutputArg::augment_args(C::command())
		.name(app.name)
		.about(app.about)
		.version(app.version)
		.max_term_width(MAX_HELP_WIDTH)
		.disable_help_flag(true)
		.disable_version_flag(true)
		.arg_required_else_help(true);
	augment(command, app)
}
