use crate::exit_code::USAGE_EXIT;
use crate::scratch::{Scratch, text};

const WIDE_TERMINAL: &str = "200";
const MAX_HELP_WIDTH: usize = 100;
const CLAP_HELP_COMMAND: &str = "help ";
const HELLO_ABOUT_LAST_WORD: &str = "columns";

fn help_text(scratch: &Scratch) -> String {
	let assert = scratch
		.demo()
		.env("COLUMNS", WIDE_TERMINAL)
		.arg("--help")
		.assert()
		.success();
	text(&assert.get_output().stdout)
}

fn description(line: &str) -> Option<&str> {
	line.trim_start()
		.split_once("  ")
		.map(|(_, description)| description.trim_start())
}

#[test]
fn help_exits_zero() {
	let scratch = Scratch::new();
	let assert = scratch.demo().arg("--help").assert().success();
	assert!(text(&assert.get_output().stdout).contains("Usage: demo"));
}

#[test]
fn help_is_lowercase_and_fits() {
	let scratch = Scratch::new();
	let help = help_text(&scratch);
	let widest = help.lines().map(|line| line.chars().count()).max().unwrap();
	assert!(widest <= MAX_HELP_WIDTH, "{widest}: {help}");
	let about = help.lines().next().unwrap();
	assert!(about.starts_with(char::is_lowercase), "{help}");
	let uppercase_list: Vec<&str> = help
		.lines()
		.filter(|line| line.starts_with("  "))
		.filter(|line| !line.trim_start().starts_with(CLAP_HELP_COMMAND))
		.filter_map(description)
		.filter(|description| description.starts_with(char::is_uppercase))
		.collect();
	assert_eq!(uppercase_list, Vec::<&str>::new(), "{help}");
}

#[test]
fn long_description_wraps_at_the_help_width() {
	let scratch = Scratch::new();
	let help = help_text(&scratch);
	let hello_line = help
		.lines()
		.find(|line| line.trim_start().starts_with("hello"))
		.unwrap();
	assert!(!hello_line.contains(HELLO_ABOUT_LAST_WORD), "{help}");
	assert!(help.contains(HELLO_ABOUT_LAST_WORD), "{help}");
}

#[test]
fn no_argument_prints_help_and_exits_usage() {
	let scratch = Scratch::new();
	let assert = scratch.demo().assert().code(USAGE_EXIT);
	let output = assert.get_output();
	assert_eq!(text(&output.stdout), "");
	assert!(text(&output.stderr).contains("Usage: demo"));
}

#[test]
fn unknown_command_exits_usage() {
	let scratch = Scratch::new();
	let assert = scratch.demo().arg("bogus").assert().code(USAGE_EXIT);
	let output = assert.get_output();
	assert_eq!(text(&output.stdout), "");
	assert!(text(&output.stderr).contains("'bogus'"));
}
