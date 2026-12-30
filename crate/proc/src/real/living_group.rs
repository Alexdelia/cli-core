use rustix::process::{Pid, test_kill_process_group};

use super::own_child::{OwnChild, adopts_orphan, own_child_list, reap};

pub(super) fn has_living_member(group: Pid) -> bool {
	if adopts_orphan() {
		reap_ended_orphan(group);
	}
	test_kill_process_group(group).is_ok()
}

pub(super) fn is_ended_orphan(child: &OwnChild, group: Pid) -> bool {
	let is_member = i32::try_from(child.process.group) == Ok(group.as_raw_pid());
	let is_leader = child.process.identity.pid == child.process.group;
	child.has_ended && is_member && !is_leader
}

fn reap_ended_orphan(group: Pid) {
	for child in own_child_list() {
		if is_ended_orphan(&child, group) {
			reap(child.process.identity);
		}
	}
}
