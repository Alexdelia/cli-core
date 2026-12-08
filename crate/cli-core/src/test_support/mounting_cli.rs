use std::ffi::OsString;

use app::{Context, Exit};
use clap::{Parser, Subcommand};
use ui::OutputOption;

use crate::{Command, Mount, dispatch};

pub(crate) const HELLO_EXIT: Exit = Exit::Code(9);

#[derive(Debug, Parser)]
pub(crate) struct MountingCli {
	#[command(subcommand)]
	command: MountingCommand,
}

impl MountingCli {
	pub(crate) fn into_command(self) -> MountingCommand {
		self.command
	}
}

#[derive(Debug, Subcommand)]
pub(crate) enum MountingCommand {
	#[command(flatten)]
	Core(Command),
	#[command(about = "say hello")]
	Hello,
}

pub(crate) fn mounted_dispatch<'mount>(
	mount: &'mount Mount<'mount>,
) -> impl FnOnce(MountingCli, &[OsString], OutputOption, Context<'_>) -> Exit + 'mount {
	move |cli, argument_list, option, context| match cli.command {
		MountingCommand::Core(core) => dispatch(&core, argument_list, option, mount, context),
		MountingCommand::Hello => HELLO_EXIT,
	}
}
