use std::cell::Cell;
use std::ffi::OsString;

use ui::{ChildExit, Prose};

use super::launch::Launch;
use super::launch_end::{ANSWER, LaunchEnd};
use super::launch_step::{LaunchStep, NoLaunchStep};
use crate::session::End;

struct NotedStep<'note>(&'note Cell<bool>);

impl LaunchStep for NotedStep<'_> {
	fn before_command(&mut self, _word_list: &[OsString]) -> Result<(), Prose> {
		self.0.set(true);
		Ok(())
	}
}

fn told(word_list: &[&str]) -> String {
	let told_list: Vec<OsString> = word_list.iter().map(OsString::from).collect();
	format!("{launch:?}", launch = Launch::told(&told_list))
}

#[test]
fn command_starts_after_the_options() {
	assert_eq!(
		told(&["--", "ls", "-l"]),
		r#"Launch { argv: ["ls", "-l"], takes_terminal: false, word_list: [] }"#
	);
	assert_eq!(
		told(&["--ctty", "--", "ls"]),
		r#"Launch { argv: ["ls"], takes_terminal: true, word_list: [] }"#
	);
	assert_eq!(
		told(&["--word", "--ctty", "--ctty", "--", "ls"]),
		r#"Launch { argv: ["ls"], takes_terminal: true, word_list: ["--ctty"] }"#
	);
	assert_eq!(told(&["--ctty", "ls"]), told(&["--ctty", "--", "ls"]));
}

#[test]
fn command_named_like_an_option_stays_the_command() {
	assert_eq!(
		told(&["--", "--ctty", "--"]),
		r#"Launch { argv: ["--ctty", "--"], takes_terminal: false, word_list: [] }"#
	);
}

#[test]
fn launch_without_a_command_answers_and_does_nothing() {
	let is_taken = Cell::new(false);
	let launch_end = Launch::told(&[]).become_command_after(NotedStep(&is_taken));
	assert_eq!(
		launch_end,
		LaunchEnd {
			end: End::Exited(Some(ChildExit::Code(ANSWER))),
			refusal: None,
		}
	);
	assert!(!is_taken.get());
	assert_eq!(NotedStep(&is_taken).before_command(&[]), Ok(()));
	assert!(is_taken.get());
}

#[test]
fn no_step_lets_every_command_start() {
	assert_eq!(NoLaunchStep.before_command(&["folder".into()]), Ok(()));
}
