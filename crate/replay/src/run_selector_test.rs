use clap::error::ErrorKind;
use clap::{Args as _, Command, FromArgMatches as _};
use ui::label;

use crate::{RunChoice, RunSelector};

fn selector_command() -> Command {
	RunSelector::augment_args(Command::new("report"))
}

fn parsed(word_list: &[&str]) -> Result<RunSelector, ErrorKind> {
	selector_command()
		.try_get_matches_from(word_list)
		.map(|matches| RunSelector::from_arg_matches(&matches).unwrap())
		.map_err(|error| error.kind())
}

#[test]
fn bare_selector_takes_defaults() {
	let selector = parsed(&["report"]).unwrap();
	assert_eq!(selector.run, None);
	assert!(!selector.any_scope);
	assert!(!selector.list);
	assert!(!selector.debug);
	assert_eq!(selector.limit, 20);
}

#[test]
fn every_flag_is_read() {
	let selector = parsed(&["report", "hello", "--any-scope", "--list", "--limit", "3"]).unwrap();
	assert_eq!(selector.run, Some(RunChoice::Process(label!("hello"))));
	assert!(selector.any_scope);
	assert!(selector.list);
	assert_eq!(selector.limit, 3);
	assert!(parsed(&["report", "--debug"]).unwrap().debug);
}

#[test]
fn limit_without_list_is_usage_error() {
	assert_eq!(
		parsed(&["report", "--limit", "3"]).err(),
		Some(ErrorKind::MissingRequiredArgument)
	);
}

#[test]
fn debug_with_list_is_usage_error() {
	assert_eq!(
		parsed(&["report", "--list", "--debug"]).err(),
		Some(ErrorKind::ArgumentConflict)
	);
}

#[test]
fn selector_neither_run_nor_tool_is_usage_error() {
	let error = selector_command()
		.try_get_matches_from(["report", "Hello"])
		.unwrap_err()
		.to_string();
	assert!(
		error.contains("'Hello' is neither a run nor a tool name"),
		"{error}"
	);
	assert!(!error.contains("label"), "{error}");
}

#[test]
fn selector_passes_clap_debug_assert() {
	selector_command().debug_assert();
}
