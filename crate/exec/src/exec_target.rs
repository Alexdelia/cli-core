use std::ffi::OsString;

use clap::Args;
use ui::Label;

#[derive(Args, Clone, Debug)]
pub struct ExecTarget {
	#[arg(
		last = true,
		required = true,
		num_args = 1..,
		value_names = ["PROGRAM", "ARG"],
		help = "program to run, then its arguments"
	)]
	pub command: Vec<OsString>,
	#[arg(
		long,
		value_name = "LABEL",
		value_parser = Label::parse,
		help = "task label, default the program file name"
	)]
	pub label: Option<Label>,
}
