use std::collections::BTreeSet;
use std::ops::ControlFlow;

use rustix::process::Signal;

use super::held_tree::HeldTree;
use super::live_process::{LiveProcess, ProcessIdentity};
use super::own_child::OwnChild;
use super::process_table::{LiveTable, ProcessTable};
use super::session_member::{session_leader, with_descendant_list};
use crate::runner::Leftover;

pub(super) const PASS_LIMIT: usize = 5;

pub(super) struct SessionSweep {
	further_session_set: BTreeSet<u32>,
	held_session_set: BTreeSet<u32>,
	killed_list: Vec<ProcessIdentity>,
	launcher: u32,
	leader: Option<ProcessIdentity>,
	noted_list: Vec<LiveProcess>,
	stopping_list: Vec<ProcessIdentity>,
}

impl SessionSweep {
	pub(super) async fn end(&mut self, launcher_reaped: bool) {
		let mut pid_list = BTreeSet::new();
		for _ in 0..PASS_LIMIT {
			let process_list = LiveTable.process_list_together().await;
			let pass = self.kill_pass(launcher_reaped, &LiveTable, &process_list, &mut pid_list);
			if pass.is_break() {
				break;
			}
		}
		self.finish_kill(launcher_reaped, &LiveTable, &pid_list);
	}

	fn finish_kill<T>(&self, launcher_reaped: bool, table: &T, pid_list: &BTreeSet<u32>)
	where
		T: ProcessTable,
	{
		if !pid_list.is_empty() {
			tracing::debug!(?pid_list, "killed what was left of the session");
		}
		if table.adopts_orphan() {
			table.wait_ended(&self.killed_list);
			self.reap_in(launcher_reaped, table, &table.own_child_list());
		}
	}

	fn has_noted(&self, identity: ProcessIdentity) -> bool {
		self.noted_list
			.iter()
			.any(|process| process.identity == identity)
	}

	fn holds(&self, process: &LiveProcess, launcher_reaped: bool, session: Option<u32>) -> bool {
		Some(process.session) == session
			|| self.further_session_set.contains(&process.session)
			|| (!launcher_reaped && process.identity.pid == self.launcher)
			|| self.has_noted(process.identity)
	}

	pub(super) fn is_still_stopping(&self) -> bool {
		self.is_still_stopping_in(&LiveTable)
	}

	pub(super) fn is_still_stopping_in<T>(&self, table: &T) -> bool
	where
		T: ProcessTable,
	{
		self.stopping_list
			.iter()
			.any(|identity| table.sight(*identity).is_some())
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
		for member in tree.seen_list() {
			let _: bool = self.held_session_set.insert(member.session);
			if !self.has_noted(member.identity) {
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
			let process_list = table.process_list();
			let pass = self.kill_pass(launcher_reaped, table, &process_list, &mut pid_list);
			if pass.is_break() {
				break;
			}
		}
		self.finish_kill(launcher_reaped, table, &pid_list);
	}

	fn kill_pass<T>(
		&mut self,
		launcher_reaped: bool,
		table: &T,
		process_list: &[LiveProcess],
		pid_list: &mut BTreeSet<u32>,
	) -> ControlFlow<()>
	where
		T: ProcessTable,
	{
		self.note_in(launcher_reaped, process_list);
		let due_list = self.not_killed();
		if due_list.is_empty() {
			return ControlFlow::Break(());
		}
		let killed_list = self.kill_due(table, &due_list);
		pid_list.extend(killed_list.iter().map(|identity| identity.pid));
		ControlFlow::Continue(())
	}

	pub(super) async fn leftover(&mut self, session_list: &[u32]) -> Vec<Leftover> {
		if self.may_have_left(session_list, &LiveTable) {
			let process_list = LiveTable.process_list_together().await;
			self.leftover_in(&process_list, &LiveTable)
		} else {
			Vec::new()
		}
	}

	pub(super) fn leftover_in<T>(
		&mut self,
		process_list: &[LiveProcess],
		table: &T,
	) -> Vec<Leftover>
	where
		T: ProcessTable,
	{
		self.note_in(true, process_list);
		let leftover_list: Vec<Leftover> = self
			.not_killed()
			.into_iter()
			.filter_map(|identity| {
				let pid = identity.pid;
				table.name(identity).map(|name| Leftover { name, pid })
			})
			.collect();
		if leftover_list.is_empty() && table.adopts_orphan() {
			self.reap_in(true, table, &table.own_child_list());
		}
		leftover_list
	}

	pub(super) fn may_have_left<T>(&mut self, session_list: &[u32], table: &T) -> bool
	where
		T: ProcessTable,
	{
		self.tell_session_in(session_list, table);
		if !table.adopts_orphan() {
			return true;
		}
		let child_list = table.own_child_list();
		let process_list: Vec<LiveProcess> = child_list.iter().map(|child| child.process).collect();
		let session = self.own_session(&process_list);
		let is_left = child_list
			.iter()
			.any(|child| !child.has_ended && self.holds(&child.process, true, session));
		if !is_left {
			self.reap_in(true, table, &child_list);
		}
		is_left
	}

	pub(super) const fn new(launcher: u32) -> Self {
		Self {
			further_session_set: BTreeSet::new(),
			held_session_set: BTreeSet::new(),
			killed_list: Vec::new(),
			launcher,
			leader: None,
			noted_list: Vec::new(),
			stopping_list: Vec::new(),
		}
	}

	fn not_killed(&self) -> Vec<ProcessIdentity> {
		self.noted_list
			.iter()
			.map(|process| process.identity)
			.filter(|identity| !self.killed_list.contains(identity))
			.collect()
	}

	pub(super) async fn note(&mut self, launcher_reaped: bool) {
		let process_list = LiveTable.process_list_together().await;
		self.note_in(launcher_reaped, &process_list);
	}

	fn note_in(&mut self, launcher_reaped: bool, process_list: &[LiveProcess]) {
		if !launcher_reaped {
			self.leader = session_leader(self.launcher, process_list).or(self.leader);
		}
		let session = self.own_session(process_list);
		self.noted_list = with_descendant_list(process_list, |process| {
			self.holds(process, launcher_reaped, session)
		});
		self.held_session_set
			.extend(self.noted_list.iter().map(|process| process.session));
	}

	pub(super) fn note_now(&mut self, launcher_reaped: bool) {
		self.note_in(launcher_reaped, &LiveTable.process_list());
	}

	fn own_session(&self, process_list: &[LiveProcess]) -> Option<u32> {
		let session = self.leader.map_or(self.launcher, |leader| leader.pid);
		let taken_over = process_list.iter().any(|process| {
			process.identity.pid == session && Some(process.identity) != self.leader
		});
		(!taken_over).then_some(session)
	}

	fn reap_in<T>(&self, launcher_reaped: bool, table: &T, child_list: &[OwnChild])
	where
		T: ProcessTable,
	{
		let caller_session = table.caller_session();
		let process_list: Vec<LiveProcess> = child_list.iter().map(|child| child.process).collect();
		let session = self.own_session(&process_list);
		for child in child_list {
			let process = &child.process;
			let is_launcher = !launcher_reaped && process.identity.pid == self.launcher;
			let is_ours = self.holds(process, launcher_reaped, session)
				|| self.killed_list.contains(&process.identity)
				|| (Some(process.session) != caller_session
					&& self.held_session_set.contains(&process.session));
			if child.has_ended && is_ours && !is_launcher {
				table.reap(process.identity);
			}
		}
	}

	pub(super) fn tell_session(&mut self, session_list: &[u32]) {
		self.tell_session_in(session_list, &LiveTable);
	}

	fn tell_session_in<T>(&mut self, session_list: &[u32], table: &T)
	where
		T: ProcessTable,
	{
		let caller_session = table.caller_session();
		self.further_session_set = session_list
			.iter()
			.copied()
			.filter(|session| Some(*session) != caller_session)
			.collect();
	}

	pub(super) fn terminate(&mut self) -> bool {
		self.terminate_in(&LiveTable)
	}

	pub(super) fn terminate_in<T>(&mut self, table: &T) -> bool
	where
		T: ProcessTable,
	{
		self.stopping_list = self
			.noted_list
			.iter()
			.filter(|process| process.group != self.launcher)
			.map(|process| process.identity)
			.filter(|identity| table.signal(*identity, Signal::TERM).is_ok())
			.collect();
		!self.stopping_list.is_empty()
	}
}
