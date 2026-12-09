use std::ffi::OsString;
use std::path::Path;

use app::test_support::demo_app::DEMO;
use app::test_support::help_check::{
	assert_every_argument_is_documented, assert_help_is_lowercase,
};
use app::{command, unaugmented};
use clap::FromArgMatches as _;
use clap_complete::engine::complete;
use completion::{ShellCommand, ShellKind};
use config::ConfigCommand;
use replay::RunChoice;
use ui::label;

use crate::test_support::mounting_cli::{MountingCli, MountingCommand};
use crate::{Command, augment};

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

#[test]
fn app_mounts_shell_as_a_nested_subcommand() {
	let cli = parsed(&["demo", "shell", "init", "bash", "--complete-alias", "/x"]);
	assert!(matches!(
		cli.into_command(),
		MountingCommand::Core(Command::Shell(ShellCommand::Init { complete_alias, shell: ShellKind::Bash }))
			if complete_alias == Path::new("/x")
	));
}

#[test]
fn completion_offers_each_core_subcommand() {
	let offered = complete(
		&mut command::<MountingCli>(DEMO, augment),
		vec!["demo".into(), "".into()],
		1,
		None,
	)
	.unwrap();
	let offered_name_list: Vec<String> = offered
		.iter()
		.map(|candidate| candidate.get_value().to_string_lossy().into_owned())
		.collect();
	for name in [
		"config", "doctor", "exec", "replay", "report", "shell", "hello",
	] {
		assert!(
			offered_name_list.contains(&name.to_owned()),
			"{offered_name_list:?}"
		);
	}
}

#[test]
fn app_mounts_replay_and_report_with_a_run_selector() {
	assert!(matches!(
		parsed(&["demo", "replay", "latest"]).into_command(),
		MountingCommand::Core(Command::Replay(selector))
			if selector.run == Some(RunChoice::Run("latest".to_owned()))
	));
	assert!(matches!(
		parsed(&["demo", "report", "exec", "--list"]).into_command(),
		MountingCommand::Core(Command::Report(selector))
			if selector.list && selector.run == Some(RunChoice::Process(label!("exec")))
	));
}
