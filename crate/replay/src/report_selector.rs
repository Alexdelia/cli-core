use clap::Args;

#[derive(Args, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReportSelector {
	#[arg(
		long,
		conflicts_with = "list",
		display_order = 5,
		help = "show every diagnostic, untouched ones included"
	)]
	pub all: bool,
	#[arg(
		long,
		conflicts_with = "list",
		display_order = 6,
		help = "show task lines and infos of a report"
	)]
	pub verbose: bool,
}
