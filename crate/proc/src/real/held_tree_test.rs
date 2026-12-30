use super::held_tree::{HOLD_LIMIT, HeldTree, STOP_PROBE_LIMIT};
use super::live_process::LiveProcess;
use crate::test_support::fake_process_table::{FakeProcessTable, OWN_SESSION, TableCall, live};

const LEADER: LiveProcess = live(100, OWN_SESSION, 100);

fn killed_pid_list(table: &FakeProcessTable, root_list: &[LiveProcess]) -> Vec<u32> {
	let identity_list: Vec<_> = root_list.iter().map(|root| root.identity).collect();
	HeldTree::hold_all(table, &identity_list)
		.kill()
		.iter()
		.map(|identity| identity.pid)
		.collect()
}

#[test]
fn every_member_is_stopped_before_a_group_is_killed_and_child_groups_go_first() {
	let [child, grandchild] = [live(101, 100, 100), live(102, 101, 102)];
	let table = FakeProcessTable::new(&[LEADER, child]).forking(&[grandchild]);
	assert_eq!(killed_pid_list(&table, &[LEADER, child]), [102, 101, 100]);
	assert_eq!(
		table.call_list(),
		[
			TableCall::Stop(100),
			TableCall::Stop(101),
			TableCall::Stop(102),
			TableCall::KillGroup(102),
			TableCall::KillGroup(100),
			TableCall::Kill(102),
			TableCall::Kill(101),
			TableCall::Kill(100),
		]
	);
}

#[test]
fn group_of_the_caller_is_never_killed_as_a_whole() {
	let launcher = live(LEADER.identity.pid, OWN_SESSION, OWN_SESSION);
	let child = live(101, LEADER.identity.pid, 101);
	let table = FakeProcessTable::new(&[launcher, child]);
	assert_eq!(killed_pid_list(&table, &[launcher, child]), [101, 100]);
	assert_eq!(
		table.call_list(),
		[
			TableCall::Stop(100),
			TableCall::Stop(101),
			TableCall::KillGroup(101),
			TableCall::Kill(101),
			TableCall::Kill(100),
		]
	);
}

#[test]
fn child_forked_while_its_parent_was_stopping_is_held() {
	let table = FakeProcessTable::new(&[LEADER])
		.forking(&[live(101, 100, 101)])
		.stopping_after(STOP_PROBE_LIMIT - 1);
	assert_eq!(killed_pid_list(&table, &[LEADER]), [101, 100]);
}

#[test]
fn process_that_never_stops_is_killed_all_the_same() {
	let table = FakeProcessTable::new(&[LEADER]).stopping_after(usize::MAX);
	assert_eq!(killed_pid_list(&table, &[LEADER]), [100]);
}

#[test]
fn holding_an_endless_fork_ends() {
	let table = FakeProcessTable::default().forking_for_ever();
	assert_eq!(killed_pid_list(&table, &[LEADER]).len(), HOLD_LIMIT + 1);
}
