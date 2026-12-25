use std::collections::BTreeSet;

use rustix::io::Result;
use rustix::process::Signal;

use super::live_process::{LiveProcess, ProcessIdentity, live_process_list, signal_process};

pub(super) const PASS_LIMIT: usize = 5;

pub(super) struct SessionSweep {
	launcher: u32,
	leader: Option<ProcessIdentity>,
	noted_list: Vec<ProcessIdentity>,
}

impl SessionSweep {
	pub(super) fn freeze(&mut self, launcher_reaped: bool) {
		self.freeze_with(launcher_reaped, live_process_list, |identity| {
			signal_process(identity, Signal::STOP)
		});
	}

	pub(super) fn freeze_with(
		&mut self,
		launcher_reaped: bool,
		process_list: impl Fn() -> Vec<LiveProcess>,
		freeze: impl Fn(ProcessIdentity) -> Result<()>,
	) {
		let mut frozen_list = Vec::new();
		for _ in 0..PASS_LIMIT {
			self.note_in(launcher_reaped, &process_list());
			let before = frozen_list.len();
			for identity in &self.noted_list {
				if !frozen_list.contains(identity) && freeze(*identity).is_ok() {
					frozen_list.push(*identity);
				}
			}
			if frozen_list.len() == before {
				break;
			}
		}
	}

	fn holds(&self, process: &LiveProcess, launcher_reaped: bool, session: Option<u32>) -> bool {
		Some(process.session) == session
			|| (!launcher_reaped && process.identity.pid == self.launcher)
			|| self.noted_list.contains(&process.identity)
	}

	pub(super) fn kill(&mut self, launcher_reaped: bool) {
		self.kill_with(launcher_reaped, live_process_list, |identity| {
			signal_process(identity, Signal::KILL)
		});
	}

	pub(super) fn kill_with(
		&mut self,
		launcher_reaped: bool,
		process_list: impl Fn() -> Vec<LiveProcess>,
		kill: impl Fn(ProcessIdentity) -> Result<()>,
	) {
		let mut killed_list = BTreeSet::new();
		for _ in 0..PASS_LIMIT {
			self.note_in(launcher_reaped, &process_list());
			if self.noted_list.is_empty() {
				break;
			}
			let killed = self
				.noted_list
				.iter()
				.filter(|identity| kill(**identity).is_ok())
				.map(|identity| identity.pid);
			killed_list.extend(killed);
		}
		if !killed_list.is_empty() {
			tracing::debug!(pid_list = ?killed_list, "killed what was left of the session");
		}
	}

	pub(super) const fn new(launcher: u32) -> Self {
		Self {
			launcher,
			leader: None,
			noted_list: Vec::new(),
		}
	}

	pub(super) fn note(&mut self, launcher_reaped: bool) {
		self.note_in(launcher_reaped, &live_process_list());
	}

	fn note_in(&mut self, launcher_reaped: bool, process_list: &[LiveProcess]) {
		if !launcher_reaped {
			self.leader = session_leader(self.launcher, process_list).or(self.leader);
		}
		let session = self.own_session(process_list);
		self.noted_list = with_descendant_list(process_list, |process| {
			self.holds(process, launcher_reaped, session)
		});
	}

	fn own_session(&self, process_list: &[LiveProcess]) -> Option<u32> {
		let session = self.leader.map_or(self.launcher, |leader| leader.pid);
		let taken_over = process_list.iter().any(|process| {
			process.identity.pid == session && Some(process.identity) != self.leader
		});
		(!taken_over).then_some(session)
	}
}

fn session_leader(launcher: u32, process_list: &[LiveProcess]) -> Option<ProcessIdentity> {
	let by_pid = process_list
		.iter()
		.find(|process| process.identity.pid == launcher);
	let forked = process_list
		.iter()
		.find(|process| process.parent == launcher && process.leads_session());
	by_pid
		.filter(|process| process.leads_session())
		.or(forked)
		.map(|process| process.identity)
}

fn with_descendant_list(
	process_list: &[LiveProcess],
	is_root: impl Fn(&LiveProcess) -> bool,
) -> Vec<ProcessIdentity> {
	let (mut found_list, mut rest): (Vec<LiveProcess>, Vec<LiveProcess>) =
		process_list.iter().copied().partition(is_root);
	let mut next = 0;
	while let Some(parent) = found_list.get(next).map(|process| process.identity.pid) {
		let (child_list, other_list): (Vec<LiveProcess>, Vec<LiveProcess>) = rest
			.into_iter()
			.partition(|process| process.parent == parent);
		found_list.extend(child_list);
		rest = other_list;
		next = next.saturating_add(1);
	}
	found_list
		.into_iter()
		.map(|process| process.identity)
		.collect()
}
