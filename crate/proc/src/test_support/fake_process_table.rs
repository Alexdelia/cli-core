use std::cell::{Cell, RefCell};

use rustix::io::{Errno, Result};
use rustix::process::Signal;

use crate::real::live_process::{LiveProcess, ProcessIdentity};
use crate::real::process_table::{ProcessTable, Sighting};

pub(crate) const OWN_SESSION: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TableCall {
	Kill(u32),
	KillGroup(u32),
	List,
	Stop(u32),
}

#[derive(Default)]
pub(crate) struct FakeProcessTable {
	call_list: RefCell<Vec<TableCall>>,
	forked_list: Vec<LiveProcess>,
	forks_for_ever: bool,
	process_list: RefCell<Vec<LiveProcess>>,
	refuses_signal: bool,
	running_probe_count: Cell<usize>,
}

impl FakeProcessTable {
	pub(crate) fn call_list(&self) -> Vec<TableCall> {
		self.call_list.borrow().clone()
	}

	fn called(&self, call: TableCall) -> Result<()> {
		self.call_list.borrow_mut().push(call);
		if self.refuses_signal {
			Err(Errno::PERM)
		} else {
			Ok(())
		}
	}

	pub(crate) fn forking(mut self, forked_list: &[LiveProcess]) -> Self {
		self.forked_list = forked_list.to_vec();
		self
	}

	pub(crate) fn forking_for_ever(mut self) -> Self {
		self.forks_for_ever = true;
		self
	}

	pub(crate) fn killed_list(&self) -> Vec<u32> {
		self.call_list
			.borrow()
			.iter()
			.filter_map(|call| match *call {
				TableCall::Kill(pid) => Some(pid),
				TableCall::KillGroup(_) | TableCall::List | TableCall::Stop(_) => None,
			})
			.collect()
	}

	pub(crate) fn new(process_list: &[LiveProcess]) -> Self {
		Self {
			process_list: RefCell::new(process_list.to_vec()),
			..Self::default()
		}
	}

	pub(crate) fn refusing_signal(mut self) -> Self {
		self.refuses_signal = true;
		self
	}

	pub(crate) fn stopping_after(self, probe_count: usize) -> Self {
		self.running_probe_count.set(probe_count);
		self
	}
}

impl ProcessTable for FakeProcessTable {
	fn caller_session(&self) -> Option<u32> {
		Some(OWN_SESSION)
	}

	fn child_list(&self, parent: u32) -> Vec<ProcessIdentity> {
		if self.forks_for_ever {
			return vec![ProcessIdentity {
				pid: parent.saturating_add(1),
				start_time: 1,
			}];
		}
		if self.running_probe_count.get() > 0 {
			return Vec::new();
		}
		self.forked_list
			.iter()
			.filter(|process| process.parent == parent)
			.map(|process| process.identity)
			.collect()
	}

	fn kill_group(&self, group: u32) -> Result<()> {
		self.called(TableCall::KillGroup(group))
	}

	fn process_list(&self) -> Vec<LiveProcess> {
		self.call_list.borrow_mut().push(TableCall::List);
		self.process_list.borrow().clone()
	}

	fn sight(&self, identity: ProcessIdentity) -> Option<Sighting> {
		let process = self
			.process_list
			.borrow()
			.iter()
			.chain(&self.forked_list)
			.find(|process| process.identity == identity)
			.copied()?;
		let left = self.running_probe_count.get();
		self.running_probe_count.set(left.saturating_sub(1));
		Some(Sighting {
			process,
			stopped: left == 0,
		})
	}

	fn signal(&self, identity: ProcessIdentity, signal: Signal) -> Result<()> {
		if signal == Signal::STOP {
			return self.called(TableCall::Stop(identity.pid));
		}
		self.called(TableCall::Kill(identity.pid))?;
		self.process_list
			.borrow_mut()
			.retain(|process| process.identity != identity);
		Ok(())
	}
}

pub(crate) const fn live(pid: u32, parent: u32, session: u32) -> LiveProcess {
	started_at(1, pid, parent, session)
}

pub(crate) const fn started_at(
	start_time: u64,
	pid: u32,
	parent: u32,
	session: u32,
) -> LiveProcess {
	LiveProcess {
		group: session,
		identity: ProcessIdentity { pid, start_time },
		parent,
		session,
	}
}
