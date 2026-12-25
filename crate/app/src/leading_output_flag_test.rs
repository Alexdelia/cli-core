use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;

use clap::Command;

use crate::leading_output_flag::output_flag_before_subcommand;
use crate::test_support::bare_cli::{NestedCli, SelectorCli};
use crate::test_support::demo_app::DEMO;
use crate::{command, unaugmented};

fn selector_command() -> Command {
	command::<SelectorCli>(DEMO, unaugmented)
}

fn keeps_conflict(command: Command, word_list: &[&str]) -> bool {
	let argument_list: Vec<OsString> = word_list.iter().map(OsString::from).collect();
	output_flag_before_subcommand(command, &argument_list).is_args_conflicts_with_subcommands_set()
}

#[test]
fn only_output_flag_before_a_subcommand_lifts_the_conflict() {
	for word_list in [
		vec!["demo", "--markup", "hello"],
		vec!["demo", "--markup", "help"],
		vec![
			"demo",
			"--color",
			"never",
			"--live=never",
			"--markup",
			"greet",
			"--",
			"world",
		],
	] {
		assert!(
			!keeps_conflict(selector_command(), &word_list),
			"{word_list:?}"
		);
	}
}

#[test]
fn other_line_keeps_the_conflict() {
	for word_list in [
		vec![],
		vec!["demo"],
		vec!["demo", "hello"],
		vec!["demo", "help"],
		vec!["demo", "--markup"],
		vec!["demo", "--color"],
		vec!["demo", "--color", "hello"],
		vec!["demo", "--markup", "lint", "hello"],
		vec!["demo", "--markup", "--", "hello"],
		vec!["demo", "--all", "hello"],
		vec!["demo", "--help", "hello"],
		vec!["demo", "-V", "hello"],
	] {
		assert!(
			keeps_conflict(selector_command(), &word_list),
			"{word_list:?}"
		);
	}
}

#[test]
fn help_is_an_argument_when_its_subcommand_is_disabled() {
	assert!(keeps_conflict(
		selector_command().disable_help_subcommand(true),
		&["demo", "--markup", "help"]
	));
}

#[test]
fn argument_outside_unicode_keeps_the_conflict() {
	let argument_list = [OsString::from("demo"), OsString::from_vec(vec![0xff])];
	assert!(
		output_flag_before_subcommand(selector_command(), &argument_list)
			.is_args_conflicts_with_subcommands_set()
	);
}

#[test]
fn conflict_is_lifted_only_where_the_output_flag_sits() {
	let argument_list = ["demo", "nested", "--markup", "hello"].map(OsString::from);
	let command =
		output_flag_before_subcommand(command::<NestedCli>(DEMO, unaugmented), &argument_list);
	assert!(command.is_args_conflicts_with_subcommands_set());
	assert!(
		!command
			.find_subcommand("nested")
			.unwrap()
			.is_args_conflicts_with_subcommands_set()
	);
}
