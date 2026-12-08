use std::ffi::OsString;

use app::{Context, Exit};
use cli_core::ui::OutputOption;

use crate::cli::{Cli, Command};
use crate::hello::hello;

pub(crate) fn dispatch(
	cli: Cli,
	argument_list: &[OsString],
	option: OutputOption,
	mut context: Context<'_>,
) -> Exit {
	match cli.into_command() {
		Command::Core(core) => cli_core::dispatch(&core, argument_list, option, context),
		Command::Hello => hello(&mut context),
	}
}
