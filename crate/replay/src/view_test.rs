use clap::CommandFactory as _;

use crate::test_support::show_cli::ShowCli;
use crate::{REPLAY_ABOUT, REPORT_ABOUT};

#[test]
fn each_view_shows_its_about_in_help() {
	let help = ShowCli::command().render_help().to_string();
	assert!(help.contains(REPLAY_ABOUT), "{help}");
	assert!(help.contains(REPORT_ABOUT), "{help}");
}
