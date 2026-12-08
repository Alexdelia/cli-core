use clap::error::ErrorKind;
use clap::{ColorChoice, FromArgMatches as _, Parser};
use ui::{GlyphMode, LiveChoice, OutputOption};

use crate::test_support::demo_app::DEMO;
use crate::test_support::demo_cli::DemoCli;
use crate::{OutputArg, command, unaugmented};

#[derive(Debug, Parser)]
struct MountsOutputArg {
	#[command(flatten)]
	output: OutputArg,
}

fn option_of(argument_list: &[&str]) -> OutputOption {
	let matches = command::<DemoCli>(DEMO, unaugmented)
		.try_get_matches_from(argument_list)
		.unwrap();
	OutputArg::from_arg_matches(&matches).unwrap().option()
}

#[test]
fn absent_flags_give_the_default_option() {
	assert_eq!(option_of(&["demo", "hello"]), OutputOption::default());
}

#[test]
fn every_flag_lands_in_the_option() {
	let option = option_of(&[
		"demo",
		"--color=always",
		"--live=never",
		"--glyphs=ascii",
		"hello",
	]);
	assert_eq!(option.color, Some(ColorChoice::Always));
	assert_eq!(option.live, Some(LiveChoice::Never));
	assert_eq!(option.glyph, Some(GlyphMode::Ascii));
	assert!(!option.markup);
}

#[test]
fn markup_flag_lands_in_the_option() {
	assert!(option_of(&["demo", "--markup", "hello"]).markup);
}

#[test]
fn global_flags_are_accepted_after_the_subcommand() {
	let option = option_of(&["demo", "greet", "--color=never", "world"]);
	assert_eq!(option.color, Some(ColorChoice::Never));
}

#[test]
fn output_option_group_has_its_own_heading() {
	let command = command::<DemoCli>(DEMO, unaugmented);
	for id in ["color", "live", "markup", "glyph"] {
		let argument = command.get_arguments().find(|arg| arg.get_id() == id);
		assert_eq!(
			argument.and_then(clap::Arg::get_help_heading),
			Some("Output options"),
			"{id}"
		);
	}
}

#[test]
fn live_conflicts_with_markup() {
	let error = command::<DemoCli>(DEMO, unaugmented)
		.try_get_matches_from(["demo", "--live=always", "--markup", "hello"])
		.unwrap_err();
	assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
}

#[test]
fn live_and_color_take_when_value() {
	let matches = command::<DemoCli>(DEMO, unaugmented)
		.try_get_matches_from(["demo", "--live=never", "--color=always", "hello"])
		.unwrap();
	assert_eq!(
		matches.get_one::<LiveChoice>("live"),
		Some(&LiveChoice::Never)
	);
	assert_eq!(
		matches.get_one::<ColorChoice>("color"),
		Some(&ColorChoice::Always)
	);
}

#[test]
fn help_and_version_flag_pair_is_ours() {
	let command = command::<DemoCli>(DEMO, unaugmented);
	let help_of = |id: &str| {
		command
			.get_arguments()
			.find(|argument| argument.get_id() == id)
			.and_then(|argument| argument.get_help())
			.map(ToString::to_string)
	};
	assert_eq!(help_of("help").as_deref(), Some("print help"));
	assert_eq!(help_of("version").as_deref(), Some("print version"));
}

#[test]
fn help_lists_the_flags_in_a_fixed_order() {
	let help = command::<DemoCli>(DEMO, unaugmented)
		.render_help()
		.to_string();
	let position = |flag: &str| help.find(flag).unwrap();
	let order = [
		"--help",
		"--version",
		"--color",
		"--live",
		"--markup",
		"--glyphs",
	];
	let positions = order.map(position);
	assert!(positions.is_sorted());
}

#[test]
#[should_panic(expected = "Argument names must be unique")]
fn mounting_output_arg_in_the_app_cli_is_a_duplicate() {
	command::<MountsOutputArg>(DEMO, unaugmented).debug_assert();
}
