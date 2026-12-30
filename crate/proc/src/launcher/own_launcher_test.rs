use std::ffi::OsString;

use super::launch::Launch;
use super::own_launcher::OwnLauncher;

const LAUNCHER: OwnLauncher = OwnLauncher::new(&["launch-child"]);

fn word_list(text: &str) -> Vec<OsString> {
	text.split(' ').map(OsString::from).collect()
}

#[test]
fn words_of_the_launcher_open_the_launch_of_the_rest() {
	assert_eq!(
		LAUNCHER.enter(&word_list("demo launch-child -- ls -l")),
		Some(Launch::told(&word_list("ls -l")))
	);
}

#[test]
fn every_other_argument_list_registers_the_launcher() {
	assert_eq!(LAUNCHER.enter(&[]), None);
	for text in ["demo", "demo exec launch-child", "demo launch-children"] {
		assert_eq!(LAUNCHER.enter(&word_list(text)), None, "{text}");
	}
	assert_eq!(OwnLauncher::registered(), Some(LAUNCHER));
}

#[test]
fn first_registration_is_kept() {
	assert_eq!(LAUNCHER.enter(&word_list("demo")), None);
	assert_eq!(OwnLauncher::new(&["later"]).enter(&word_list("demo")), None);
	assert_eq!(OwnLauncher::registered(), Some(LAUNCHER));
}

#[test]
fn launcher_of_two_words_needs_both() {
	let launcher = OwnLauncher::new(&["internal", "launch"]);
	assert!(
		launcher
			.enter(&word_list("demo internal launch ls"))
			.is_some()
	);
	assert_eq!(launcher.enter(&word_list("demo internal list")), None);
	assert_eq!(launcher.enter(&word_list("demo internal")), None);
}

#[test]
fn launcher_without_a_word_is_no_launcher() {
	let wordless = OwnLauncher::new(&[]);
	assert_eq!(wordless.enter(&word_list("demo ls")), None);
	assert_ne!(OwnLauncher::registered(), Some(wordless));
}
