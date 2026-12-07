use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::process::ExitStatus;

use ui::ChildExit;

pub(super) fn child_exit(wait: io::Result<ExitStatus>) -> Option<ChildExit> {
	wait.ok().and_then(exit_of)
}

fn exit_of(status: ExitStatus) -> Option<ChildExit> {
	status
		.code()
		.map(ChildExit::Code)
		.or_else(|| status.signal().map(ChildExit::Signal))
}
