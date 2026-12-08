use app::{Context, Exit};
use clap::Subcommand;
use ui::OutputOption;

use crate::ConfigView;
use crate::init::init;
use crate::show::show;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Subcommand)]
pub enum ConfigCommand {
	#[command(about = "write a commented-out template, refuse an existing file")]
	Init,
	#[command(about = "print the effective config, each key marked default or file")]
	Show,
}

#[must_use]
pub fn config_command(
	command: ConfigCommand,
	view: &dyn ConfigView,
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	match command {
		ConfigCommand::Init => init(view, option, context),
		ConfigCommand::Show => show(view, option, context),
	}
}
