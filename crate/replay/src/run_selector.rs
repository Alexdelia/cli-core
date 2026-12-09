use clap::Args;

use crate::RunChoice;

const DEFAULT_LIST_LIMIT: usize = 20;

#[derive(Args, Clone, Debug, PartialEq, Eq)]
pub struct RunSelector {
	#[arg(long, help = "include runs of every scope")]
	pub any_scope: bool,
	#[arg(long, conflicts_with = "list", help = "show debug records")]
	pub debug: bool,
	#[arg(
		long,
		value_name = "N",
		default_value_t = DEFAULT_LIST_LIMIT,
		requires = "list",
		help = "number of runs to list"
	)]
	pub limit: usize,
	#[arg(long, help = "list runs, newest first, instead of showing one")]
	pub list: bool,
	#[arg(
		value_name = "RUN|TOOL",
		help = "run id, prefix or latest, or a tool name",
		long_help = "run id, unique prefix or latest, or a tool name for its latest run here\n\ndefault: picker on a terminal, list otherwise",
		value_parser = RunChoice::parse
	)]
	pub run: Option<RunChoice>,
}
