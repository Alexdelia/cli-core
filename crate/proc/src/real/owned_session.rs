use std::collections::{BTreeMap, BTreeSet};

use super::live_process::{LiveProcess, ProcessIdentity};
use super::session_member::session_leader;

pub(super) struct OwnedSession {
	first_start_map: BTreeMap<u32, u64>,
	launcher: u32,
	leader: Option<ProcessIdentity>,
	told_set: BTreeSet<u32>,
}

impl OwnedSession {
	pub(super) fn among(
		&self,
		process_list: &[LiveProcess],
		caller_session: Option<u32>,
	) -> BTreeSet<u32> {
		self.first_start_map
			.keys()
			.copied()
			.filter(|session| caller_session.is_some_and(|caller| caller != *session))
			.filter(|session| !self.is_reused(*session, process_list))
			.chain(self.own(process_list))
			.chain(self.told_set.iter().copied())
			.collect()
	}

	fn is_reused(&self, session: u32, process_list: &[LiveProcess]) -> bool {
		let first_start = self.first_start_map.get(&session);
		process_list
			.iter()
			.find(|process| process.identity.pid == session)
			.is_some_and(|process| Some(&process.identity.start_time) > first_start)
	}

	pub(super) const fn new(launcher: u32) -> Self {
		Self {
			first_start_map: BTreeMap::new(),
			launcher,
			leader: None,
			told_set: BTreeSet::new(),
		}
	}

	pub(super) fn note_leader(&mut self, process_list: &[LiveProcess]) {
		self.leader = session_leader(self.launcher, process_list).or(self.leader);
	}

	fn own(&self, process_list: &[LiveProcess]) -> Option<u32> {
		let session = self.leader.map_or(self.launcher, |leader| leader.pid);
		let taken_over = process_list.iter().any(|process| {
			process.identity.pid == session && Some(process.identity) != self.leader
		});
		(!taken_over).then_some(session)
	}

	pub(super) fn saw(&mut self, process_list: &[LiveProcess]) {
		for process in process_list {
			let start_time = process.identity.start_time;
			let first_start = self
				.first_start_map
				.entry(process.session)
				.or_insert(start_time);
			*first_start = start_time.min(*first_start);
		}
	}

	pub(super) fn tell(&mut self, session_list: &[u32], caller_session: Option<u32>) {
		self.told_set = session_list
			.iter()
			.copied()
			.filter(|session| Some(*session) != caller_session)
			.collect();
	}
}
