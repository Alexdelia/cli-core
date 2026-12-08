use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
pub(crate) struct Cli {
	#[command(subcommand)]
	command: Command,
}

impl Cli {
	pub(crate) fn into_command(self) -> Command {
		self.command
	}
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
	#[command(flatten)]
	Core(cli_core::Command),
	#[command(
		about = "say hello, with a description long enough to prove that the help wraps at one hundred columns"
	)]
	Hello,
}
