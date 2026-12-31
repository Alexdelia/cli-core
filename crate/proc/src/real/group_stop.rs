use std::collections::BTreeSet;

use super::live_process::{LiveProcess, ProcessIdentity};
use super::process_table::ProcessTable;

#[derive(Default)]
pub(super) struct GroupStop {
	asked_set: BTreeSet<u32>,
	waited_list: Vec<ProcessIdentity>,
}

impl GroupStop {
	pub(super) fn ask<T>(&mut self, table: &T, process_list: &[LiveProcess]) -> bool
	where
		T: ProcessTable,
	{
		let caller_session = table.caller_session();
		for process in process_list {
			let is_foreign = caller_session.is_none_or(|session| session == process.session);
			if !is_foreign
				&& !self.asked_set.contains(&process.group)
				&& table.terminate_group_of(process).is_ok()
			{
				let _: bool = self.asked_set.insert(process.group);
			}
		}
		self.waited_list = process_list
			.iter()
			.filter(|process| self.asked_set.contains(&process.group))
			.map(|process| process.identity)
			.collect();
		!self.waited_list.is_empty()
	}

	pub(super) fn is_waited_for<T>(&self, table: &T) -> bool
	where
		T: ProcessTable,
	{
		self.waited_list
			.iter()
			.any(|identity| table.sight(*identity).is_some())
	}
}
