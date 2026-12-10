use clap::error::ErrorKind;
use clap::{Args as _, Command, FromArgMatches as _};
use ui::label;

use crate::{ANY_SCOPE_ARG_ID, RUN_ARG_ID, RunChoice, RunSelector};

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

#[test]
fn exported_arg_ids_name_the_selector_args() {
	let id_list: Vec<String> = selector_command()
		.get_arguments()
		.map(|argument| argument.get_id().to_string())
		.collect();
	assert!(
		id_list.contains(&ANY_SCOPE_ARG_ID.to_owned()),
		"{id_list:?}"
	);
	assert!(id_list.contains(&RUN_ARG_ID.to_owned()), "{id_list:?}");
}

#[test]
fn help_lists_scope_then_list_then_debug_then_limit() {
	let help = selector_command().render_help().to_string();
	let position_list: Vec<usize> = ["--any-scope", "--list", "--debug", "--limit"]
		.iter()
		.map(|flag| help.find(flag).unwrap())
		.collect();
	assert!(position_list.is_sorted(), "{help}");
}
