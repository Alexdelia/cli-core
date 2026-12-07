use std::os::fd::BorrowedFd;

use rustix::event::{PollFd, PollFlags, Timespec, poll};

pub(super) fn hung_up(fd: BorrowedFd<'_>) -> bool {
	let mut fd_list = [PollFd::new(&fd, PollFlags::IN)];
	poll(&mut fd_list, Some(&Timespec::default()))
		.is_ok_and(|_| fd_list[0].revents().contains(PollFlags::HUP))
}
