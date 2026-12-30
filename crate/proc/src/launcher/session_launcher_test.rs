use std::path::{Path, PathBuf};

use super::own_launcher::OwnLauncher;
use super::session_launcher::SessionLauncher;
use crate::program::Program;

fn assert_told(launcher: &SessionLauncher, on_terminal: bool, expected: &[&str]) {
	let program = Program::new("ls", "/").arg("-l");
	assert_eq!(launcher.argument_list(&program, on_terminal), expected);
}

#[test]
fn own_launcher_is_told_its_words_first() {
	let launcher = SessionLauncher::own(OwnLauncher::new(&["internal", "launch"]));
	assert_told(&launcher, false, &["internal", "launch", "--", "ls", "-l"]);
	assert_told(
		&launcher,
		true,
		&["internal", "launch", "--ctty", "--", "ls", "-l"],
	);
}

#[test]
fn setsid_waits_for_the_command_it_may_fork() {
	let launcher = SessionLauncher::setsid(PathBuf::from("/demo/setsid"));
	assert_told(&launcher, false, &["--wait", "--", "ls", "-l"]);
	assert_told(&launcher, true, &["--ctty", "--wait", "--", "ls", "-l"]);
}

#[test]
fn own_launcher_is_the_running_executable_even_when_its_file_is_gone() {
	assert_eq!(
		SessionLauncher::own(OwnLauncher::new(&["launch"])).executable(),
		Path::new("/proc/self/exe")
	);
	assert_eq!(
		SessionLauncher::setsid(PathBuf::from("/demo/setsid")).executable(),
		Path::new("/demo/setsid")
	);
}
