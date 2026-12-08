use clap::error::ErrorKind;

use crate::test_support::demo_app::DEMO;
use crate::test_support::demo_cli::DemoCli;
use crate::{AppId, command, unaugmented};

#[test]
fn command_passes_clap_debug_assert() {
	command::<DemoCli>(DEMO, unaugmented).debug_assert();
}

#[test]
fn command_is_named_after_the_app() {
	let command = command::<DemoCli>(DEMO, unaugmented);
	assert_eq!(command.get_name(), "demo");
	assert_eq!(
		command.get_about().map(ToString::to_string).as_deref(),
		Some("a demo app")
	);
	assert_eq!(command.get_version(), Some("1.2.3"));
}

#[test]
fn version_flag_prints_name_and_version() {
	let error = command::<DemoCli>(DEMO, unaugmented)
		.try_get_matches_from(["demo", "-V"])
		.unwrap_err();
	assert_eq!(error.kind(), ErrorKind::DisplayVersion);
	assert_eq!(error.render().to_string(), "demo 1.2.3\n");
}

#[test]
fn help_flag_is_ours_and_lowercase() {
	let error = command::<DemoCli>(DEMO, unaugmented)
		.try_get_matches_from(["demo", "--help"])
		.unwrap_err();
	assert_eq!(error.kind(), ErrorKind::DisplayHelp);
	assert!(error.render().to_string().contains("print help"));
}

#[test]
fn no_argument_asks_for_help() {
	let error = command::<DemoCli>(DEMO, unaugmented)
		.try_get_matches_from(["demo"])
		.unwrap_err();
	assert_eq!(
		error.kind(),
		ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
	);
}

fn augmented(command: clap::Command, app: AppId) -> clap::Command {
	command.about(app.env_prefix)
}

#[test]
fn command_applies_the_augment() {
	let command = command::<DemoCli>(DEMO, augmented);
	assert_eq!(
		command.get_about().map(ToString::to_string).as_deref(),
		Some("DEMO")
	);
}
