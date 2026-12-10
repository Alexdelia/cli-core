use clap::{Parser, Subcommand};
use replay::{REPLAY_ABOUT, REPORT_ABOUT, RunSelector};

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
	#[command(about = REPLAY_ABOUT)]
	Replay(RunSelector),
	#[command(about = REPORT_ABOUT)]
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
