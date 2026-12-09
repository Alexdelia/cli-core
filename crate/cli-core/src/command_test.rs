use std::ffi::OsString;

use app::test_support::demo_app::DEMO;
use app::test_support::help_check::{
	assert_every_argument_is_documented, assert_help_is_lowercase,
};
use app::{command, unaugmented};
use clap::FromArgMatches as _;
use config::ConfigCommand;

use crate::Command;
use crate::test_support::mounting_cli::{MountingCli, MountingCommand};

fn parsed(word_list: &[&str]) -> MountingCli {
	let matches = command::<MountingCli>(DEMO, unaugmented)
		.try_get_matches_from(word_list)
		.unwrap();
	MountingCli::from_arg_matches(&matches).unwrap()
}

#[test]
fn app_mounts_core_as_a_flattened_variant() {
	let cli = parsed(&["demo", "exec", "--", "ls", "-l"]);
	assert!(matches!(
		cli.into_command(),
		MountingCommand::Core(Command::Exec(target))
			if target.command == [OsString::from("ls"), OsString::from("-l")]
	));
}

#[test]
fn app_variants_stay_beside_the_core_ones() {
	assert!(matches!(
		parsed(&["demo", "hello"]).into_command(),
		MountingCommand::Hello
	));
}

#[test]
fn mounted_command_passes_clap_debug_assert() {
	command::<MountingCli>(DEMO, unaugmented).debug_assert();
}

#[test]
fn mounted_help_is_documented_and_lowercase() {
	let command = command::<MountingCli>(DEMO, unaugmented);
	assert_every_argument_is_documented(&command);
	assert_help_is_lowercase(&command);
}

#[test]
fn app_mounts_config_as_a_nested_subcommand() {
	assert!(matches!(
		parsed(&["demo", "config", "show"]).into_command(),
		MountingCommand::Core(Command::Config(ConfigCommand::Show))
	));
	assert!(matches!(
		parsed(&["demo", "config", "init"]).into_command(),
		MountingCommand::Core(Command::Config(ConfigCommand::Init))
	));
}

#[test]
fn app_mounts_doctor_as_a_subcommand() {
	assert!(matches!(
		parsed(&["demo", "doctor"]).into_command(),
		MountingCommand::Core(Command::Doctor)
	));
}
