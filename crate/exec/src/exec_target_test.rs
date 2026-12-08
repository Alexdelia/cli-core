use std::ffi::OsString;

use app::test_support::demo_app::DEMO;
use app::test_support::help_check::{
	assert_every_argument_is_documented, assert_help_is_lowercase,
};
use app::{command, unaugmented};
use clap::error::ErrorKind;
use ui::{Label, label};

use crate::test_support::exec_cli::ExecCli;

fn try_parse(word_list: &[&str]) -> Result<clap::ArgMatches, clap::Error> {
	command::<ExecCli>(DEMO, unaugmented).try_get_matches_from(word_list)
}

#[test]
fn exec_command_passes_clap_debug_assert() {
	command::<ExecCli>(DEMO, unaugmented).debug_assert();
}

#[test]
fn exec_help_is_documented_and_lowercase() {
	let command = command::<ExecCli>(DEMO, unaugmented);
	assert_every_argument_is_documented(&command);
	assert_help_is_lowercase(&command);
}

#[test]
fn exec_usage_requires_the_double_dash() {
	let error = try_parse(&["demo", "exec", "ls"]).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::UnknownArgument);
	assert!(error.to_string().contains("-- <PROGRAM> [ARG]..."));
}

#[test]
fn exec_without_a_program_is_refused() {
	let error = try_parse(&["demo", "exec"]).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
}

#[test]
fn exec_rejects_the_pty_flag() {
	let error = try_parse(&["demo", "exec", "--pty", "--", "ls"]).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::UnknownArgument);
}

#[test]
fn exec_label_must_be_a_valid_label() {
	let error = try_parse(&["demo", "exec", "--label", "Bad Label", "--", "ls"]).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::ValueValidation);
}

#[test]
fn exec_keeps_the_program_arguments_after_the_double_dash() {
	let matches = try_parse(&[
		"demo", "exec", "--label", "probe", "--", "ls", "-l", "--all",
	])
	.unwrap();
	let exec = matches.subcommand_matches("exec").unwrap();
	let command: Vec<&OsString> = exec.get_many("command").unwrap().collect();
	assert_eq!(command, ["ls", "-l", "--all"]);
	assert_eq!(exec.get_one::<Label>("label"), Some(&label!("probe")));
}
