use clap::{Parser, Subcommand};
use replay::RunSelector;

#[derive(Debug, Parser)]
pub(crate) struct RunViewCli {
	#[command(subcommand)]
	command: RunViewCommand,
}

impl RunViewCli {
	pub(crate) fn into_command(self) -> RunViewCommand {
		self.command
	}
}

#[derive(Debug, Subcommand)]
pub(crate) enum RunViewCommand {
	#[command(about = "show a run as it was printed")]
	Replay(RunSelector),
	#[command(about = "show the final state of a run")]
	Report(RunSelector),
}

#[derive(Debug, Parser)]
pub(crate) struct ForeignReportCli {
	#[command(subcommand)]
	command: ForeignReportCommand,
}

#[derive(Debug, Subcommand)]
pub(crate) enum ForeignReportCommand {
	#[command(about = "print the app report")]
	Report {
		#[arg(help = "report name")]
		name: String,
	},
}
