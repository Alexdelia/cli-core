use rustix::io::Errno;

use super::group_signal::launcher_not_yet_in_session;

#[test]
fn only_a_missing_group_of_an_unreaped_child_falls_back_to_its_pid() {
	assert!(launcher_not_yet_in_session(Errno::SRCH, false));
	assert!(!launcher_not_yet_in_session(Errno::SRCH, true));
	assert!(!launcher_not_yet_in_session(Errno::PERM, false));
	assert!(!launcher_not_yet_in_session(Errno::PERM, true));
}
