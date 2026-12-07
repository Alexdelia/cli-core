use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::process::ExitStatus;

use ui::ChildExit;

use super::exit_status::child_exit;

#[test]
fn child_exit_keeps_code_or_signal() {
	assert_eq!(
		child_exit(Ok(ExitStatus::from_raw(3 << 8))),
		Some(ChildExit::Code(3))
	);
	assert_eq!(
		child_exit(Ok(ExitStatus::from_raw(9))),
		Some(ChildExit::Signal(9))
	);
	assert_eq!(child_exit(Err(io::Error::other("wait failed"))), None);
}
