use app::test_support::demo_app::DEMO;
use app::{AppId, command, unaugmented};
use clap::FromArgMatches as _;
use clap::error::ErrorKind;
use clap_complete::engine::ArgValueCandidates;
use replay::RunSelector;
use ui::run_dir::RunScopeName;

use crate::augment;
use crate::test_support::mounting_cli::MountingCli;
use crate::test_support::run_view_cli::{ForeignReportCli, RunViewCli, RunViewCommand};

const WORKTREE: RunScopeName = RunScopeName {
	any_flag: "--any-worktree",
	noun: "worktree",
};

const SCOPED_DEMO: AppId = AppId {
	scope: Some(WORKTREE),
	..DEMO
};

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

fn run_view(app: AppId, word_list: &[&str]) -> Result<RunSelector, ErrorKind> {
	command::<RunViewCli>(app, augment)
		.try_get_matches_from(word_list)
		.map(|matches| RunViewCli::from_arg_matches(&matches).unwrap())
		.map(|cli| match cli.into_command() {
			RunViewCommand::Replay(selector) | RunViewCommand::Report(selector) => selector,
		})
		.map_err(|error| error.kind())
}

fn view_help(app: AppId, view: &str) -> String {
	command::<RunViewCli>(app, augment)
		.find_subcommand_mut(view)
		.unwrap()
		.render_long_help()
		.to_string()
}

#[test]
fn any_flag_is_named_from_the_app_scope() {
	for view in ["replay", "report"] {
		let selector = run_view(SCOPED_DEMO, &["demo", view, "hello", "--any-worktree"]).unwrap();
		assert!(selector.any_scope, "{view}");
		assert_eq!(
			run_view(SCOPED_DEMO, &["demo", view, "--any-scope"]).err(),
			Some(ErrorKind::UnknownArgument),
			"{view}"
		);
		let help = view_help(SCOPED_DEMO, view);
		assert!(help.contains("--any-worktree"), "{help}");
		assert!(help.contains("include runs of every worktree"), "{help}");
	}
}

#[test]
fn app_without_scope_has_no_any_flag() {
	for view in ["replay", "report"] {
		let help = view_help(DEMO, view);
		assert!(!help.contains("--any-"), "{help}");
		assert!(!run_view(DEMO, &["demo", view]).unwrap().any_scope);
	}
}

#[test]
fn run_view_offers_run_candidates() {
	let mut command = command::<RunViewCli>(DEMO, augment);
	for view in ["replay", "report"] {
		let run = command
			.find_subcommand_mut(view)
			.unwrap()
			.get_arguments()
			.find(|argument| argument.get_id() == "run")
			.unwrap();
		assert!(run.get::<ArgValueCandidates>().is_some(), "{view}");
	}
}

#[test]
fn augmented_run_view_passes_clap_debug_assert() {
	command::<RunViewCli>(SCOPED_DEMO, augment).debug_assert();
	command::<RunViewCli>(DEMO, augment).debug_assert();
}

#[test]
fn report_without_a_run_selector_is_kept() {
	let augmented = command::<ForeignReportCli>(SCOPED_DEMO, augment);
	augmented.clone().debug_assert();
	let report = augmented.find_subcommand("report").unwrap();
	let id_list: Vec<&str> = report
		.get_arguments()
		.map(|argument| argument.get_id().as_str())
		.collect();
	assert_eq!(id_list, ["name"]);
}
