use app::test_support::demo_app::DEMO;
use app::{command, unaugmented};

use crate::augment;
use crate::test_support::mounting_cli::MountingCli;

fn subcommand_name_list(command: &clap::Command) -> Vec<String> {
	command
		.get_subcommands()
		.map(|subcommand| subcommand.get_name().to_owned())
		.collect()
}

#[test]
fn augment_keeps_the_core_subcommands() {
	let augmented = command::<MountingCli>(DEMO, augment);
	assert_eq!(augmented.get_name(), "demo");
	assert_eq!(
		subcommand_name_list(&augmented),
		subcommand_name_list(&command::<MountingCli>(DEMO, unaugmented))
	);
}

#[test]
fn augmented_command_passes_clap_debug_assert() {
	command::<MountingCli>(DEMO, augment).debug_assert();
}
