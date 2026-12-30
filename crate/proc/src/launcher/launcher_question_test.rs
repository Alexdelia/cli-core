use std::path::PathBuf;

use rustix::io::Errno;

use super::launcher_question::{launches, never_started};
use super::session_launcher::SessionLauncher;
use crate::program::UninheritedEnv;

#[test]
fn launcher_that_cannot_start_does_not_launch() {
	for errno in [Errno::NOENT, Errno::ACCESS, Errno::NOEXEC] {
		assert!(!never_started(errno.into()).unwrap(), "{errno}");
	}
}

#[test]
fn launcher_the_system_had_no_room_for_is_not_judged() {
	let error = never_started(Errno::AGAIN.into()).unwrap_err();
	assert_eq!(error.raw_os_error(), Some(Errno::AGAIN.raw_os_error()));
}

#[test]
fn missing_launcher_does_not_launch() {
	let launcher = SessionLauncher::setsid(PathBuf::from("/lost/setsid"));
	let uninherited = UninheritedEnv::new(&["DEMO_SECRET"]);
	assert!(!launches(&launcher, uninherited).unwrap());
}
