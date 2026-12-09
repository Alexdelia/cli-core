use std::ffi::OsString;

use app::{Context, Exit};
use clap::{Parser, Subcommand};
use exec::{ExecTarget, exec};
use ui::OutputOption;

use crate::{RunSelector, View, show_run};

#[derive(Debug, Parser)]
pub(crate) struct ShowCli {
	#[command(subcommand)]
	command: ShowCommand,
}

#[derive(Debug, Subcommand)]
enum ShowCommand {
	#[command(about = "run a program as one logged task")]
	Exec(ExecTarget),
	#[command(about = "show a past run again")]
	Replay(RunSelector),
	#[command(about = "show the final state of a run, waiting for one still in progress")]
	Report(RunSelector),
}

pub(crate) fn dispatch(
	cli: ShowCli,
	argument_list: &[OsString],
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	match cli.command {
		ShowCommand::Exec(target) => exec(&target, argument_list, option, context),
		ShowCommand::Replay(selector) => show_run(View::Replay, &selector, option, context),
		ShowCommand::Report(selector) => show_run(View::Report, &selector, option, context),
	}
}
