use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;

use super::launch::Launch;
use super::launch_word::{read_word_list, told_word_list};
use super::own_launcher::OwnLauncher;
use super::session_launcher::SessionLauncher;
use crate::program::Program;

fn strange_word_list() -> Vec<OsString> {
	["--", "--ctty", "--word", "", "two words", "line\nend"]
		.map(OsString::from)
		.into_iter()
		.chain([OsString::from_vec(vec![0xFF, b'/', 0x80])])
		.collect()
}

#[test]
fn word_of_any_kind_comes_back_as_it_was_given() {
	let program = Program::new("ls", "/").arg("--word").arg("-l");
	let launcher = SessionLauncher::own(OwnLauncher::new(&["launch"]));
	for on_terminal in [false, true] {
		let told = launcher.argument_list(
			&program.clone().tell_launcher(strange_word_list()),
			on_terminal,
		);
		let (word_list, rest) = read_word_list(&told[1..]);
		assert_eq!(word_list, strange_word_list());
		assert_eq!(rest, &launcher.argument_list(&program, on_terminal)[1..]);
	}
}

#[test]
fn word_stands_between_the_registered_words_and_the_terminal() {
	let program = Program::new("ls", "/").tell_launcher(vec!["folder".into(), "7".into()]);
	let launcher = SessionLauncher::own(OwnLauncher::new(&["launch"]));
	assert_eq!(
		launcher.argument_list(&program, true),
		[
			"launch", "--word", "folder", "--word", "7", "--ctty", "--", "ls"
		]
	);
}

#[test]
fn foreign_launcher_is_told_no_word() {
	let program = Program::new("ls", "/");
	let launcher = SessionLauncher::setsid("/demo/setsid".into());
	assert_eq!(
		launcher.argument_list(&program.clone().tell_launcher(strange_word_list()), false),
		launcher.argument_list(&program, false)
	);
}

#[test]
fn command_without_a_word_is_told_as_ever() {
	assert_eq!(told_word_list(&[]).count(), 0);
	let told = ["--", "ls", "--word", "x"].map(OsString::from);
	assert_eq!(read_word_list(&told), (Vec::new(), told.as_slice()));
}

#[test]
fn option_without_its_word_is_no_word() {
	let told = ["--word", "folder", "--word"].map(OsString::from);
	assert_eq!(
		read_word_list(&told),
		(vec!["folder".into()], [OsString::from("--word")].as_slice())
	);
	assert_eq!(Launch::told(&[]), Launch::told(&["--".into()]));
}
