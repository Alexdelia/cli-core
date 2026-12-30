use std::collections::BTreeSet;

use super::held_tree::HeldTree;
use super::live_process::{LiveProcess, ProcessIdentity};
use super::process_table::{LiveTable, ProcessTable};

pub(super) const PASS_LIMIT: usize = 5;

pub(super) struct SessionSweep {
	killed_list: Vec<ProcessIdentity>,
	launcher: u32,
	leader: Option<ProcessIdentity>,
	noted_list: Vec<ProcessIdentity>,
}

impl SessionSweep {
	fn holds(&self, process: &LiveProcess, launcher_reaped: bool, session: Option<u32>) -> bool {
		Some(process.session) == session
			|| (!launcher_reaped && process.identity.pid == self.launcher)
			|| self.noted_list.contains(&process.identity)
	}

	pub(super) fn kill(&mut self, launcher_reaped: bool) {
		self.kill_in(launcher_reaped, &LiveTable);
	}

	fn kill_due<T>(&mut self, table: &T, due_list: &[ProcessIdentity]) -> Vec<ProcessIdentity>
	where
		T: ProcessTable,
	{
		let tree = HeldTree::hold_all(table, due_list);
		let killed_list = tree.kill();
		for member in tree.member_list() {
			if !self.noted_list.contains(member) {
				self.noted_list.push(*member);
			}
		}
		self.killed_list.extend(&killed_list);
		killed_list
	}

	pub(super) fn kill_in<T>(&mut self, launcher_reaped: bool, table: &T)
	where
		T: ProcessTable,
	{
		let mut pid_list = BTreeSet::new();
		for _ in 0..PASS_LIMIT {
			self.note_in(launcher_reaped, &table.process_list());
			let due_list = self.not_killed();
			if due_list.is_empty() {
				break;
			}
			let killed_list = self.kill_due(table, &due_list);
			pid_list.extend(killed_list.iter().map(|identity| identity.pid));
		}
		if !pid_list.is_empty() {
			tracing::debug!(?pid_list, "killed what was left of the session");
		}
	}

	pub(super) const fn new(launcher: u32) -> Self {
		Self {
			killed_list: Vec::new(),
			launcher,
			leader: None,
			noted_list: Vec::new(),
		}
	}

	fn not_killed(&self) -> Vec<ProcessIdentity> {
		self.noted_list
			.iter()
			.copied()
			.filter(|identity| !self.killed_list.contains(identity))
			.collect()
	}

	pub(super) fn note(&mut self, launcher_reaped: bool) {
		self.note_in(launcher_reaped, &LiveTable.process_list());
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
