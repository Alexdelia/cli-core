use clap::{Parser, Subcommand};

use super::demo_cli::DemoCommand;

#[derive(Debug, Parser)]
pub struct BareCli {
	#[command(subcommand)]
	pub command: Option<DemoCommand>,
}

#[derive(Debug, Parser)]
#[command(arg_required_else_help = true)]
pub struct HelpfulCli {
	#[command(subcommand)]
	pub command: Option<DemoCommand>,
}

#[derive(Debug, Parser)]
pub struct PositionalCli {
	#[command(subcommand)]
	pub command: Option<DemoCommand>,
	#[arg(help = "which target to build")]
	pub target: Option<String>,
}

#[derive(Debug, Parser)]
#[command(args_conflicts_with_subcommands = true)]
pub struct SelectorCli {
	#[arg(long, help = "run every check")]
	pub all: bool,
	#[command(subcommand)]
	pub command: Option<DemoCommand>,
	#[arg(help = "which check to run")]
	pub selector: Vec<String>,
}

#[derive(Debug, Parser)]
#[command(args_conflicts_with_subcommands = true)]
pub struct NestedCli {
	#[command(subcommand)]
	pub command: Option<NestedCommand>,
	#[arg(help = "which check to run")]
	pub selector: Vec<String>,
}

#[derive(Debug, Subcommand)]
pub enum NestedCommand {
	#[command(about = "nested command", args_conflicts_with_subcommands = true)]
	Nested {
		#[command(subcommand)]
		command: Option<DemoCommand>,
		#[arg(help = "which name to use")]
		name: Vec<String>,
	},
}
