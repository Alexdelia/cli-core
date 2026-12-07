use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
pub struct DemoCli {
	#[command(subcommand)]
	pub command: DemoCommand,
}

#[derive(Debug, PartialEq, Eq, Subcommand)]
pub enum DemoCommand {
	#[command(about = "greet someone")]
	Greet {
		#[arg(help = "who to greet")]
		name: String,
	},
	#[command(about = "say hello")]
	Hello,
}
