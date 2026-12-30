use std::cell::Cell;
use std::ffi::OsString;

use ui::ChildExit;

use super::launch::Launch;
use super::launch_end::{ANSWER, LaunchEnd};
use crate::session::End;

fn told(word_list: &[&str]) -> String {
	let told_list: Vec<OsString> = word_list.iter().map(OsString::from).collect();
	format!("{launch:?}", launch = Launch::told(&told_list))
}

#[test]
fn command_starts_after_the_options() {
	assert_eq!(
		told(&["--", "ls", "-l"]),
		r#"Launch { argv: ["ls", "-l"], takes_terminal: false }"#
	);
	assert_eq!(
		told(&["--ctty", "--", "ls"]),
		r#"Launch { argv: ["ls"], takes_terminal: true }"#
	);
	assert_eq!(told(&["--ctty", "ls"]), told(&["--ctty", "--", "ls"]));
}

#[test]
fn command_named_like_an_option_stays_the_command() {
	assert_eq!(
		told(&["--", "--ctty", "--"]),
		r#"Launch { argv: ["--ctty", "--"], takes_terminal: false }"#
	);
}

#[test]
fn launch_without_a_command_answers_and_does_nothing() {
	let step_count = Cell::new(0_u32);
	let step = || {
		step_count.set(step_count.get() + 1);
		Ok(())
	};
	assert_eq!(step(), Ok(()));
	let launch_end = Launch::told(&[]).become_command_after(step);
	assert_eq!(
		launch_end,
		LaunchEnd {
			end: End::Exited(Some(ChildExit::Code(ANSWER))),
			refusal: None,
		}
	);
	assert_eq!(step_count.get(), 1);
}
