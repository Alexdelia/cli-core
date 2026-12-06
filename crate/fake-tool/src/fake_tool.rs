use std::io;

use clap::{ArgAction, Parser};

use crate::tool_command::ToolCommand;

#[derive(Parser)]
#[command(
	name = "fake-tool",
	about = "scripted child process for benchmarks",
	disable_help_subcommand = true,
	disable_help_flag = true
)]
pub(crate) struct FakeTool {
	#[command(subcommand)]
	command: ToolCommand,
	#[arg(
		short,
		long,
		global = true,
		action = ArgAction::Help,
		help = "print help"
	)]
	help: Option<bool>,
}

impl FakeTool {
	pub(crate) fn run(self) -> io::Result<()> {
		self.command.run()
	}
}
