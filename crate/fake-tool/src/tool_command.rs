use std::io;

use clap::Subcommand;

use crate::line_command::LineCommand;
use crate::listen_command::ListenCommand;

#[derive(Subcommand)]
pub(crate) enum ToolCommand {
	#[command(
		name = "lines",
		about = "write numbered lines to stdout, one write per line"
	)]
	Line(LineCommand),
	#[command(about = "listen on loopback ports, print listening, accept until terminated")]
	Listen(ListenCommand),
}

impl ToolCommand {
	pub(crate) fn run(self) -> io::Result<()> {
		match self {
			Self::Line(command) => command.run(),
			Self::Listen(command) => command.run(),
		}
	}
}
