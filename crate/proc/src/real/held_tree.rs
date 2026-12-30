use std::thread;

use rustix::process::Signal;

use super::group_order::child_group_first;
use super::live_process::{LiveProcess, ProcessIdentity};
use super::process_table::ProcessTable;

pub(super) const HOLD_LIMIT: usize = 0x1000;
pub(super) const STOP_PROBE_LIMIT: usize = 100;

pub(super) struct HeldTree<'table, T> {
	member_list: Vec<ProcessIdentity>,
	seen_list: Vec<LiveProcess>,
	table: &'table T,
}

impl<'table, T> HeldTree<'table, T>
where
	T: ProcessTable,
{
	fn hold(&mut self, identity: ProcessIdentity) {
		if !self.member_list.contains(&identity) {
			let _already_ended = self.table.signal(identity, Signal::STOP);
			self.member_list.push(identity);
		}
	}

	pub(super) fn hold_all(table: &'table T, root_list: &[ProcessIdentity]) -> Self {
		let mut tree = Self {
			member_list: Vec::new(),
			seen_list: Vec::new(),
			table,
		};
		for root in root_list {
			tree.hold(*root);
		}
		for next in 0..HOLD_LIMIT {
			let Some(parent) = tree.member_list.get(next).copied() else {
				break;
			};
			let seen = tree.wait_stopped(parent);
			tree.seen_list.extend(seen);
			for child in table.child_list(parent.pid) {
				tree.hold(child);
			}
		}
		tree
	}

	pub(super) fn kill(&self) -> Vec<ProcessIdentity> {
		let killed_list = self.kill_group_list();
		self.member_list
			.iter()
			.rev()
			.copied()
			.filter(|identity| {
				let killed = self.table.signal(*identity, Signal::KILL).is_ok();
				killed || killed_list.contains(identity)
			})
			.collect()
	}

	fn kill_group_list(&self) -> Vec<ProcessIdentity> {
		let caller_session = self.table.caller_session();
		let own_list: Vec<LiveProcess> = self
			.seen_list
			.iter()
			.copied()
			.filter(|process| caller_session.is_some_and(|session| process.session != session))
			.collect();
		let killed_group_list: Vec<u32> = child_group_first(&own_list)
			.into_iter()
			.filter(|group| self.table.kill_group(*group).is_ok())
			.collect();
		own_list
			.into_iter()
			.filter(|process| killed_group_list.contains(&process.group))
			.map(|process| process.identity)
			.collect()
	}

	pub(super) fn member_list(&self) -> &[ProcessIdentity] {
		&self.member_list
	}

	fn wait_stopped(&self, identity: ProcessIdentity) -> Option<LiveProcess> {
		let mut seen = None;
		for _ in 0..STOP_PROBE_LIMIT {
			let sighting = self.table.sight(identity)?;
			seen = Some(sighting.process);
			if sighting.stopped {
				break;
			}
			thread::yield_now();
		}
		seen
	}
}
