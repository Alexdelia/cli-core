use std::ffi::OsString;

use app::{Context, Exit};
use clap::{Parser, Subcommand};
use ui::OutputOption;

use crate::{ExecTarget, exec};

#[derive(Debug, Parser)]
pub(crate) struct ExecCli {
	#[command(subcommand)]
	command: ExecCommand,
}

#[derive(Debug, Subcommand)]
pub(crate) enum ExecCommand {
	#[command(about = "run a program")]
	Exec(ExecTarget),
}

pub(crate) fn dispatch(
	cli: ExecCli,
	argument_list: &[OsString],
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	match cli.command {
		ExecCommand::Exec(target) => exec(&target, argument_list, option, context),
	}
}
