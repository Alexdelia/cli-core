use clap::{Args as _, CommandFactory};

use crate::{AppId, Augment, OutputArg};

const MAX_HELP_WIDTH: usize = 100;

#[must_use]
pub fn command<C>(app: AppId, augment: Augment) -> clap::Command
where
	C: CommandFactory,
{
	let parser = C::command();
	let bare_shows_help =
		parser.is_subcommand_required_set() || parser.is_arg_required_else_help_set();
	let command = OutputArg::augment_args(parser)
		.name(app.name)
		.about(app.about)
		.version(app.version)
		.max_term_width(MAX_HELP_WIDTH)
		.disable_help_flag(true)
		.disable_version_flag(true)
		.arg_required_else_help(bare_shows_help);
	augment(command, app)
}
