use std::ffi::OsString;

use proc::OwnLauncher;
use ui::THEME;

use crate::test_support::demo_app::DEMO;
use crate::{Exit, session_launcher};

const LAUNCHER: OwnLauncher = OwnLauncher::new(&["launch-child"]);
const ANSWER: Exit = Exit::Code(113);

fn word_list(text: &str) -> Vec<OsString> {
	text.split(' ').map(OsString::from).collect()
}

#[test]
fn every_other_command_line_is_left_to_the_application() {
	for text in ["demo", "demo exec -- ls", "demo exec -- launch-child"] {
		let exit = session_launcher(DEMO, &THEME, LAUNCHER, &word_list(text));
		assert_eq!(exit, None, "{text}");
	}
}

#[test]
fn launcher_asked_without_a_command_answers_by_its_exit_code() {
	let argument_list = word_list("demo launch-child");
	assert_eq!(
		session_launcher(DEMO, &THEME, LAUNCHER, &argument_list),
		Some(ANSWER)
	);
}
