use std::fs;
use std::os::fd::{AsFd as _, OwnedFd};
use std::process;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::retry_on_intr;
use rustix::process::{
	Pid, PidfdFlags, WaitId, WaitIdOptions, child_subreaper, getpid, pidfd_open, waitid,
};

use super::live_process::{LiveProcess, ProcessIdentity};
use crate::live_start_time::{has_ended, process_stat, stat_field_list, told_start_time};

pub(super) const AT_ONCE: Timespec = Timespec {
	tv_nsec: 0,
	tv_sec: 0,
};
pub(super) const PATIENCE: Timespec = Timespec {
	tv_nsec: 200_000_000,
	tv_sec: 0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OwnChild {
	pub has_ended: bool,
	pub process: LiveProcess,
}

impl OwnChild {
	pub(super) fn read(pid: u32) -> Option<Self> {
		let stat = process_stat(pid)?;
		let field_list = stat_field_list(&stat);
		LiveProcess::of(pid, &field_list).map(|process| Self {
			has_ended: has_ended(&field_list),
			process,
		})
	}
}

pub(super) fn adopts_orphan() -> bool {
	getpid().is_init() || child_subreaper().is_ok_and(|reaper| reaper.is_some())
}

pub(super) fn child_pid_list(parent: u32) -> Vec<u32> {
	fs::read_dir(format!("/proc/{parent}/task"))
		.into_iter()
		.flatten()
		.flatten()
		.filter_map(|thread| fs::read_to_string(thread.path().join("children")).ok())
		.flat_map(|text| pid_list(&text))
		.collect()
}

fn is_still_there(identity: ProcessIdentity) -> bool {
	process_stat(identity.pid)
		.is_some_and(|stat| told_start_time(&stat_field_list(&stat)) == Some(identity.start_time))
}

fn opened(identity: ProcessIdentity) -> Option<OwnedFd> {
	i32::try_from(identity.pid)
		.ok()
		.and_then(Pid::from_raw)
		.and_then(|pid| pidfd_open(pid, PidfdFlags::empty()).ok())
		.filter(|_| is_still_there(identity))
}

pub(super) fn own_child_list() -> Vec<OwnChild> {
	child_pid_list(process::id())
		.into_iter()
		.filter_map(OwnChild::read)
		.collect()
}

pub(super) const fn patience_after(has_ended: bool, patience: Timespec) -> Timespec {
	if has_ended { patience } else { AT_ONCE }
}

fn pid_list(text: &str) -> Vec<u32> {
	text.split_whitespace()
		.filter_map(|word| word.parse().ok())
		.collect()
}

pub(super) fn reap(identity: ProcessIdentity) {
	let options = WaitIdOptions::EXITED | WaitIdOptions::NOHANG;
	let _child_of_another: Option<_> =
		opened(identity).and_then(|process| waitid(WaitId::PidFd(process.as_fd()), options).ok());
}

pub(super) fn wait_ended(identity_list: &[ProcessIdentity], mut patience: Timespec) {
	for process in identity_list.iter().copied().filter_map(opened) {
		let mut waited = [PollFd::new(&process, PollFlags::IN)];
		let has_ended = retry_on_intr(|| poll(&mut waited, Some(&patience)));
		patience = patience_after(has_ended != Ok(0), patience);
	}
}
