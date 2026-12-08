use clap::error::ErrorKind;
use ui::test_support::captured::failing;
use ui::test_support::captured_on::captured_on;
use ui::{Terminal, UiEnv};

use crate::parse_error::{parse_error_color, write_parse_error};
use crate::test_support::demo_app::DEMO;
use crate::test_support::demo_cli::DemoCli;
use crate::{Exit, command, unaugmented};

const STDOUT_ONLY: Terminal = Terminal {
	is_terminal: true,
	size: None,
	stderr_is_terminal: false,
};
const STDERR_ONLY: Terminal = Terminal {
	is_terminal: false,
	size: None,
	stderr_is_terminal: true,
};

fn parse_error(argument_list: &[&str]) -> clap::Error {
	command::<DemoCli>(DEMO, unaugmented)
		.try_get_matches_from(argument_list)
		.expect_err("argument must fail to parse")
}

#[test]
fn failing_out_writer_is_io_error() {
	let error = parse_error(&["demo", "--help"]);
	assert_eq!(
		write_parse_error(&error, &mut failing(Some(0), None), false),
		Exit::IoError
	);
}

#[test]
fn failing_err_writer_is_io_error() {
	let error = parse_error(&["demo", "--nope"]);
	assert_eq!(
		write_parse_error(&error, &mut failing(None, Some(0)), false),
		Exit::IoError
	);
}

fn rendered_help(color: bool) -> String {
	let error = parse_error(&["demo", "--help"]);
	let mut captured = captured_on(Terminal::default());
	assert_eq!(
		write_parse_error(&error, &mut captured.stdio, color),
		Exit::Ok
	);
	captured.out.text().unwrap()
}

#[test]
fn help_is_colored_when_asked() {
	assert!(rendered_help(true).contains("\x1b["));
}

#[test]
fn help_is_plain_when_not_asked() {
	assert!(!rendered_help(false).contains('\x1b'));
}

#[test]
fn parse_error_exits_usage() {
	let error = parse_error(&["demo", "bogus"]);
	let mut captured = captured_on(Terminal::default());
	assert_eq!(
		write_parse_error(&error, &mut captured.stdio, false),
		Exit::Usage
	);
	assert_eq!(captured.out.text().unwrap(), "");
	assert!(
		captured
			.err
			.text()
			.unwrap()
			.contains("unrecognized subcommand 'bogus'")
	);
}

#[test]
fn version_goes_to_out() {
	let error = parse_error(&["demo", "-V"]);
	let mut captured = captured_on(Terminal::default());
	assert_eq!(
		write_parse_error(&error, &mut captured.stdio, false),
		Exit::Ok
	);
	assert_eq!(captured.out.text().unwrap(), "demo 1.2.3\n");
	assert_eq!(captured.err.text().unwrap(), "");
}

#[test]
fn help_and_version_color_follow_stdout() {
	for argument in ["--help", "-V"] {
		let error = parse_error(&["demo", argument]);
		assert!(
			parse_error_color(&error, STDOUT_ONLY, &UiEnv::default()),
			"{argument}"
		);
		assert!(
			!parse_error_color(&error, STDERR_ONLY, &UiEnv::default()),
			"{argument}"
		);
	}
}

#[test]
fn other_errors_color_follow_stderr() {
	let error = parse_error(&["demo", "bogus"]);
	assert_eq!(error.kind(), ErrorKind::InvalidSubcommand);
	assert!(parse_error_color(&error, STDERR_ONLY, &UiEnv::default()));
	assert!(!parse_error_color(&error, STDOUT_ONLY, &UiEnv::default()));
}
