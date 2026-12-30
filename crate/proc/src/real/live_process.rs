use std::fs;

use rustix::io::{Errno, Result};
use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};

use crate::live_start_time::{
	has_ended, live_start_time, process_stat, stat_field_list, told_start_time,
};

const PARENT_INDEX: usize = 1;
const GROUP_INDEX: usize = 2;
const SESSION_INDEX: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ProcessIdentity {
	pub pid: u32,
	pub start_time: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LiveProcess {
	pub group: u32,
	pub identity: ProcessIdentity,
	pub parent: u32,
	pub session: u32,
}

impl LiveProcess {
	pub(crate) const fn leads_session(&self) -> bool {
		self.identity.pid == self.session
	}

	pub(super) fn of(pid: u32, field_list: &[&str]) -> Option<Self> {
		let parent = field_list.get(PARENT_INDEX)?.parse().ok()?;
		let group = field_list.get(GROUP_INDEX)?.parse().ok()?;
		let session = field_list.get(SESSION_INDEX)?.parse().ok()?;
		let start_time = told_start_time(field_list)?;
		Some(Self {
			group,
			identity: ProcessIdentity { pid, start_time },
			parent,
			session,
		})
	}

	pub(crate) fn parse(pid: u32, stat: &str) -> Option<Self> {
		let field_list = stat_field_list(stat);
		if has_ended(&field_list) {
			None
		} else {
			Self::of(pid, &field_list)
		}
	}

	pub(crate) fn read(pid: u32) -> Option<Self> {
		let stat = process_stat(pid)?;
		Self::parse(pid, &stat)
	}
}

pub(super) fn live_process_list() -> Vec<LiveProcess> {
	fs::read_dir("/proc")
		.into_iter()
		.flatten()
		.flatten()
		.filter_map(|entry| entry.file_name().to_string_lossy().parse().ok())
		.filter_map(LiveProcess::read)
		.collect()
}

pub(super) fn signal_process(identity: ProcessIdentity, signal: Signal) -> Result<()> {
	let process = i32::try_from(identity.pid)
		.ok()
		.and_then(Pid::from_raw)
		.ok_or(Errno::SRCH)
		.and_then(|pid| pidfd_open(pid, PidfdFlags::empty()))?;
	if live_start_time(identity.pid) == Some(identity.start_time) {
		pidfd_send_signal(process, signal)
	} else {
		Err(Errno::SRCH)
	}
}
