use rustix::process::Pid;

use super::live_process::LiveProcess;
use super::living_group::is_ended_orphan;
use super::own_child::OwnChild;
use crate::test_support::fake_process_table::live;

const LEADER: u32 = 100;

fn is_reaped(has_ended: bool, process: LiveProcess) -> bool {
	let group = Pid::from_raw(i32::try_from(LEADER).unwrap()).unwrap();
	is_ended_orphan(&OwnChild { has_ended, process }, group)
}

#[test]
fn only_an_ended_member_beside_the_leader_is_an_ended_orphan() {
	let member = live(101, 1, LEADER);
	assert!(is_reaped(true, member));
	assert!(!is_reaped(false, member));
	assert!(!is_reaped(true, live(LEADER, 1, LEADER)));
	assert!(!is_reaped(true, live(201, 1, 200)));
}
