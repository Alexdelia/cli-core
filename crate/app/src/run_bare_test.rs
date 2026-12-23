use std::ffi::OsString;
use std::fmt::Debug;

use clap::Parser;
use ui::test_support::captured_on::captured_on;
use ui::{OutputOption, Terminal};

use crate::test_support::bare_cli::{BareCli, HelpfulCli, NestedCli, PositionalCli, SelectorCli};
use crate::test_support::sandbox::Sandbox;
use crate::{Context, Exit, run, unaugmented};

const DISPATCHED: Exit = Exit::Code(9);

#[derive(Debug)]
struct Outcome {
	err: String,
	exit: Exit,
	out: String,
}

fn echo<C>(cli: C, argument_list: &[OsString], option: OutputOption, context: Context<'_>) -> Exit
where
	C: Debug,
{
	let line = format!(
		"{cli:?} {argument_list:?} {markup} {color:?}",
		markup = option.markup,
		color = option.color
	);
	let stdio = context.stdio;
	stdio.machine().out(&line).unwrap();
	DISPATCHED
}

fn run_line<C>(word_list: &[&str]) -> Outcome
where
	C: Debug + Parser,
{
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let argument_list: Vec<OsString> = word_list.iter().map(OsString::from).collect();
	let exit = run::<C, _>(
		&argument_list,
		sandbox.context(&mut captured.stdio),
		unaugmented,
		echo,
	);
	Outcome {
		err: captured.err.text().unwrap(),
		exit,
		out: captured.out.text().unwrap(),
	}
}

fn assert_dispatched<C>(word_list: &[&str], cli: &str, option: &str)
where
	C: Debug + Parser,
{
	let outcome = run_line::<C>(word_list);
	assert_eq!(outcome.exit, DISPATCHED, "{outcome:?}");
	assert_eq!(outcome.out, format!("{cli} {word_list:?} {option}"));
	assert_eq!(outcome.err, "");
}

#[test]
fn bare_command_reaches_dispatch_without_a_subcommand() {
	assert_dispatched::<BareCli>(&["demo"], "BareCli { command: None }", "false None");
}

#[test]
fn output_flag_works_with_and_without_an_optional_subcommand() {
	assert_dispatched::<BareCli>(
		&["demo", "--color", "never", "--markup"],
		"BareCli { command: None }",
		"true Some(Never)",
	);
	for word_list in [["demo", "--markup", "hello"], ["demo", "hello", "--markup"]] {
		assert_dispatched::<BareCli>(&word_list, "BareCli { command: Some(Hello) }", "true None");
	}
}

#[test]
fn help_and_version_work_with_and_without_an_optional_subcommand() {
	let help = run_line::<BareCli>(&["demo", "--help"]);
	assert_eq!(help.exit, Exit::Ok);
	assert!(
		help.out.contains("Usage: demo [OPTIONS] [COMMAND]"),
		"{help:?}"
	);
	let subcommand_help = run_line::<BareCli>(&["demo", "hello", "--help"]);
	assert_eq!(subcommand_help.exit, Exit::Ok);
	assert!(
		subcommand_help.out.contains("Usage: demo hello"),
		"{subcommand_help:?}"
	);
	for word_list in [
		vec!["demo", "--version"],
		vec!["demo", "--version", "hello"],
		vec!["demo", "--markup", "--version", "hello"],
	] {
		for version in [
			run_line::<BareCli>(&word_list),
			run_line::<SelectorCli>(&word_list),
		] {
			assert_eq!(version.exit, Exit::Ok);
			assert_eq!(version.out, "demo 1.2.3\n");
		}
	}
}

#[test]
fn output_flag_before_help_does_not_make_it_a_selector() {
	for (word_list, usage) in [
		(vec!["demo", "--markup", "help"], "Usage: demo [OPTIONS]"),
		(
			vec!["demo", "--color", "never", "help", "hello"],
			"Usage: demo hello [OPTIONS]",
		),
	] {
		let help = run_line::<SelectorCli>(&word_list);
		assert_eq!(help.exit, Exit::Ok, "{help:?}");
		assert!(help.out.contains(usage), "{help:?}");
	}
}

#[test]
fn output_flag_before_a_nested_subcommand_does_not_make_it_a_name() {
	let hello =
		"NestedCli { command: Some(Nested { command: Some(Hello), name: [] }), selector: [] }";
	for word_list in [
		["demo", "--markup", "nested", "hello"],
		["demo", "nested", "--markup", "hello"],
		["demo", "nested", "hello", "--markup"],
	] {
		assert_dispatched::<NestedCli>(&word_list, hello, "true None");
	}
	assert_dispatched::<NestedCli>(
		&["demo", "--markup", "nested", "web", "hello"],
		"NestedCli { command: Some(Nested { command: None, name: [\"web\", \"hello\"] }), selector: [] }",
		"true None",
	);
}

#[test]
fn output_flag_on_both_sides_of_the_subcommand_uses_the_last() {
	let hello = "SelectorCli { all: false, command: Some(Hello), selector: [] }";
	assert_dispatched::<SelectorCli>(
		&["demo", "--color", "never", "hello", "--color", "always"],
		hello,
		"false Some(Always)",
	);
	assert_dispatched::<SelectorCli>(
		&["demo", "--markup", "hello", "--markup"],
		hello,
		"true None",
	);
}

#[test]
fn unknown_optional_subcommand_is_usage_error() {
	let outcome = run_line::<BareCli>(&["demo", "bogus"]);
	assert_eq!(outcome.exit, Exit::Usage);
	assert!(
		outcome.err.contains("unrecognized subcommand 'bogus'"),
		"{outcome:?}"
	);
}

#[test]
fn parser_asking_for_help_without_argument_keeps_it() {
	let outcome = run_line::<HelpfulCli>(&["demo"]);
	assert_eq!(outcome.exit, Exit::Usage);
	assert!(outcome.err.contains("Usage: demo"), "{outcome:?}");
}

#[test]
fn positional_works_beside_an_optional_subcommand() {
	for (word_list, cli) in [
		(
			vec!["demo"],
			"PositionalCli { command: None, target: None }",
		),
		(
			vec!["demo", "web"],
			"PositionalCli { command: None, target: Some(\"web\") }",
		),
		(
			vec!["demo", "hello"],
			"PositionalCli { command: Some(Hello), target: None }",
		),
		(
			vec!["demo", "web", "hello"],
			"PositionalCli { command: Some(Hello), target: Some(\"web\") }",
		),
	] {
		assert_dispatched::<PositionalCli>(&word_list, cli, "false None");
	}
}

#[test]
fn selector_list_excludes_the_subcommand() {
	for (word_list, cli) in [
		(
			vec!["demo"],
			"SelectorCli { all: false, command: None, selector: [] }",
		),
		(
			vec!["demo", "lint", "hello"],
			"SelectorCli { all: false, command: None, selector: [\"lint\", \"hello\"] }",
		),
		(
			vec!["demo", "hello"],
			"SelectorCli { all: false, command: Some(Hello), selector: [] }",
		),
	] {
		assert_dispatched::<SelectorCli>(&word_list, cli, "false None");
	}
}

#[test]
fn output_flag_before_the_subcommand_does_not_make_it_a_selector() {
	let hello = "SelectorCli { all: false, command: Some(Hello), selector: [] }";
	for word_list in [
		vec!["demo", "--markup", "--color", "never", "hello"],
		vec!["demo", "--color=never", "--markup", "hello"],
		vec!["demo", "--markup", "hello", "--color", "never"],
	] {
		assert_dispatched::<SelectorCli>(&word_list, hello, "true Some(Never)");
	}
	assert_dispatched::<SelectorCli>(
		&["demo", "--markup", "lint"],
		"SelectorCli { all: false, command: None, selector: [\"lint\"] }",
		"true None",
	);
}

#[test]
fn own_flag_makes_the_next_word_a_selector() {
	assert_dispatched::<SelectorCli>(
		&["demo", "--all", "hello"],
		"SelectorCli { all: true, command: None, selector: [\"hello\"] }",
		"false None",
	);
}
