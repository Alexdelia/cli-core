use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt as _;
use std::process;
use std::sync::Arc;

use rustix::io::{Errno, Result};
use rustix::process::{Pid, Signal, kill_process_group};

use super::live_process::{LiveProcess, ProcessIdentity, live_process_list, signal_process};
use super::own_child::{
	OwnChild, PATIENCE, adopts_orphan, child_pid_list, own_child_list, reap, wait_ended,
};
use super::shared_reading::SharedReading;
use crate::live_start_time::{process_stat, stat_field_list};

const STOPPED_STATE_LIST: [&str; 2] = ["T", "t"];

static READING: SharedReading<LiveProcess> = SharedReading::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sighting {
	pub process: LiveProcess,
	pub stopped: bool,
}

pub(crate) trait ProcessTable {
	fn adopts_orphan(&self) -> bool;

	fn caller_session(&self) -> Option<u32>;

	fn child_list(&self, parent: u32) -> Vec<ProcessIdentity>;

	fn kill_group(&self, group: u32) -> Result<()>;

	fn name(&self, identity: ProcessIdentity) -> Option<OsString>;

	fn own_child_list(&self) -> Vec<OwnChild>;

	fn process_list(&self) -> Arc<[LiveProcess]>;

	fn reap(&self, identity: ProcessIdentity);

	fn sight(&self, identity: ProcessIdentity) -> Option<Sighting>;

	fn signal(&self, identity: ProcessIdentity, signal: Signal) -> Result<()>;

	fn terminate_group_of(&self, process: &LiveProcess) -> Result<()>;

	fn wait_ended(&self, identity_list: &[ProcessIdentity]);
}

pub(super) struct LiveTable;

impl LiveTable {
	pub(super) async fn process_list_together(&self) -> Arc<[LiveProcess]> {
		READING.ask_together(live_process_list).await
	}
}

impl ProcessTable for LiveTable {
	fn adopts_orphan(&self) -> bool {
		adopts_orphan()
	}

	fn caller_session(&self) -> Option<u32> {
		LiveProcess::read(process::id()).map(|caller| caller.session)
	}

	fn child_list(&self, parent: u32) -> Vec<ProcessIdentity> {
		child_pid_list(parent)
			.into_iter()
			.filter_map(LiveProcess::read)
			.map(|process| process.identity)
			.collect()
	}

	fn kill_group(&self, group: u32) -> Result<()> {
		let leader = group_leader(group).ok_or(Errno::SRCH)?;
		kill_process_group(leader, Signal::KILL)
	}

	fn name(&self, identity: ProcessIdentity) -> Option<OsString> {
		let mut name = fs::read(format!("/proc/{pid}/comm", pid = identity.pid)).ok()?;
		let _line_end: Option<u8> = name.pop_if(|last| *last == b'\n');
		self.sight(identity).map(|_| OsString::from_vec(name))
	}

	fn own_child_list(&self) -> Vec<OwnChild> {
		own_child_list()
	}

	fn process_list(&self) -> Arc<[LiveProcess]> {
		READING.ask(live_process_list)
	}

	fn reap(&self, identity: ProcessIdentity) {
		reap(identity);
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

	fn terminate_group_of(&self, process: &LiveProcess) -> Result<()> {
		self.sight(process.identity)
			.filter(|sighting| sighting.process.group == process.group)
			.and_then(|_| group_leader(process.group))
			.map_or(Err(Errno::SRCH), |group| {
				kill_process_group(group, Signal::TERM)
			})
	}

	fn wait_ended(&self, identity_list: &[ProcessIdentity]) {
		wait_ended(identity_list, PATIENCE);
	}
}

pub(super) fn group_leader(group: u32) -> Option<Pid> {
	i32::try_from(group)
		.ok()
		.and_then(Pid::from_raw)
		.filter(|leader| !leader.is_init())
}
