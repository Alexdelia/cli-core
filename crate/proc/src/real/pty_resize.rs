use std::io;
use std::os::fd::BorrowedFd;

use rustix::io::{Errno, Result as RustixResult};
use rustix::process::{Pid, Signal};
use rustix::termios::tcsetwinsize;
use ui::TerminalSize;

use super::group_signal::signal_group;
use super::winsize::winsize;

pub(super) fn resize_pty(
	master: BorrowedFd<'_>,
	group: Option<Pid>,
	reaped: bool,
	size: TerminalSize,
) -> io::Result<()> {
	tcsetwinsize(master, winsize(size))
		.and_then(|()| group.ok_or(Errno::SRCH))
		.and_then(|target| signal_group(target, Signal::WINCH, reaped).map(drop))
		.or_else(ignore_gone)
		.map_err(io::Error::from)
}

pub(super) fn ignore_gone(error: Errno) -> RustixResult<()> {
	if error == Errno::SRCH {
		Ok(())
	} else {
		Err(error)
	}
}
