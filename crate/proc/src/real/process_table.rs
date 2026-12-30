use std::fs;
use std::process;

use rustix::io::{Errno, Result};
use rustix::process::{Pid, Signal, kill_process_group};

use super::live_process::{LiveProcess, ProcessIdentity, live_process_list, signal_process};
use crate::live_start_time::{process_stat, stat_field_list};

const STOPPED_STATE_LIST: [&str; 2] = ["T", "t"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sighting {
	pub process: LiveProcess,
	pub stopped: bool,
}

pub(crate) trait ProcessTable {
	fn caller_session(&self) -> Option<u32>;

	fn child_list(&self, parent: u32) -> Vec<ProcessIdentity>;

	fn kill_group(&self, group: u32) -> Result<()>;

	fn process_list(&self) -> Vec<LiveProcess>;

	fn sight(&self, identity: ProcessIdentity) -> Option<Sighting>;

	fn signal(&self, identity: ProcessIdentity, signal: Signal) -> Result<()>;
}

pub(super) struct LiveTable;

impl ProcessTable for LiveTable {
	fn caller_session(&self) -> Option<u32> {
		LiveProcess::read(process::id()).map(|caller| caller.session)
	}

	fn child_list(&self, parent: u32) -> Vec<ProcessIdentity> {
		fs::read_dir(format!("/proc/{parent}/task"))
			.into_iter()
			.flatten()
			.flatten()
			.filter_map(|thread| fs::read_to_string(thread.path().join("children")).ok())
			.flat_map(|text| pid_list(&text))
			.filter_map(LiveProcess::read)
			.map(|process| process.identity)
			.collect()
	}

	fn kill_group(&self, group: u32) -> Result<()> {
		let leader = group_leader(group).ok_or(Errno::SRCH)?;
		kill_process_group(leader, Signal::KILL)
	}

	fn process_list(&self) -> Vec<LiveProcess> {
		live_process_list()
	}

	fn sight(&self, identity: ProcessIdentity) -> Option<Sighting> {
		let stat = process_stat(identity.pid)?;
		let process = LiveProcess::parse(identity.pid, &stat)
			.filter(|process| process.identity == identity)?;
		let stopped = stat_field_list(&stat)
			.first()
			.is_some_and(|state| STOPPED_STATE_LIST.contains(state));
		Some(Sighting { process, stopped })
	}

	fn signal(&self, identity: ProcessIdentity, signal: Signal) -> Result<()> {
		signal_process(identity, signal)
	}
}

pub(super) fn group_leader(group: u32) -> Option<Pid> {
	i32::try_from(group)
		.ok()
		.and_then(Pid::from_raw)
		.filter(|leader| !leader.is_init())
}

fn pid_list(text: &str) -> Vec<u32> {
	text.split_whitespace()
		.filter_map(|word| word.parse().ok())
		.collect()
}
