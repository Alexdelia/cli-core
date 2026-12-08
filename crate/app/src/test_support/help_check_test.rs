use clap::builder::{PossibleValue, PossibleValuesParser};
use clap::{Arg, Command};

use super::help_check::{
	assert_every_argument_is_documented, assert_help_is_lowercase, is_lowercase_start, own_text,
	undocumented,
};
use crate::test_support::demo_app::DEMO;
use crate::test_support::demo_cli::DemoCli;
use crate::{command, unaugmented};

#[test]
fn undocumented_names_each_argument_and_subcommand_without_help() {
	let command = Command::new("root")
		.arg(Arg::new("bare"))
		.subcommand(Command::new("child").arg(Arg::new("bare_nested")));
	assert_eq!(
		undocumented(&command),
		["root bare", "child", "child bare_nested"]
	);
}

#[test]
fn is_lowercase_start_wants_every_paragraph_lowercase_and_no_final_period() {
	assert!(is_lowercase_start("print help"));
	assert!(is_lowercase_start("print help\n\n  indented\n\nsecond"));
	assert!(!is_lowercase_start("Print help"));
	assert!(!is_lowercase_start("print help."));
	assert!(!is_lowercase_start("print help\n\nSecond paragraph"));
}

#[test]
fn own_text_gathers_every_help_field_but_the_help_subcommand_s() {
	let command = Command::new("root")
		.about("about")
		.long_about("long about")
		.after_help("after")
		.after_long_help("after long")
		.arg(
			Arg::new("flag")
				.help("flag help")
				.long_help("flag long help")
				.value_parser(PossibleValuesParser::new([
					PossibleValue::new("one").help("value help")
				])),
		)
		.subcommand(Command::new("child").about("child about"))
		.subcommand(Command::new("help").about("Print this message"));
	assert_eq!(
		own_text(&command),
		[
			"about",
			"long about",
			"after",
			"after long",
			"flag help",
			"flag long help",
			"value help",
			"child about",
		]
	);
}

#[test]
fn demo_command_passes_both_checks() {
	let demo = command::<DemoCli>(DEMO, unaugmented);
	assert_help_is_lowercase(&demo);
	assert_every_argument_is_documented(&demo);
}

#[test]
#[should_panic(expected = "Bad about")]
fn capitalized_about_fails_the_lowercase_check() {
	assert_help_is_lowercase(&Command::new("root").about("Bad about"));
}

#[test]
#[should_panic(expected = "root bare")]
fn bare_argument_fails_the_documented_check() {
	assert_every_argument_is_documented(&Command::new("root").arg(Arg::new("bare")));
}
