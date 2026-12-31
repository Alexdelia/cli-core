use super::live_process::LiveProcess;
use super::own_child::OwnChild;
use super::process_table::ProcessTable as _;
use super::session_sweep::SessionSweep;
use crate::runner::Leftover;
use crate::test_support::fake_process_table::{FakeProcessTable, OWN_SESSION, live};

const LAUNCHER: u32 = 100;
const OTHER_LAUNCHER: u32 = 300;

const fn ended(process: LiveProcess) -> OwnChild {
	OwnChild {
		has_ended: true,
		process,
	}
}

const fn running(process: LiveProcess) -> OwnChild {
	OwnChild {
		has_ended: false,
		process,
	}
}

fn child_list_beside_others() -> [OwnChild; 4] {
	[
		ended(live(101, OWN_SESSION, LAUNCHER)),
		ended(live(200, OWN_SESSION, OWN_SESSION)),
		ended(live(OTHER_LAUNCHER, OWN_SESSION, OTHER_LAUNCHER)),
		ended(live(301, OWN_SESSION, OTHER_LAUNCHER)),
	]
}

#[test]
fn ended_orphan_of_the_session_is_reaped_and_the_end_of_another_command_is_not() {
	let table = FakeProcessTable::new(&[]).adopting(&child_list_beside_others());
	SessionSweep::new(LAUNCHER).kill_in(true, &table);
	assert_eq!(table.reaped_list(), [101]);
}

#[test]
fn look_without_a_live_orphan_reaps_and_reads_no_other_process() {
	let table = FakeProcessTable::new(&[]).adopting(&child_list_beside_others());
	assert!(!SessionSweep::new(LAUNCHER).may_have_left(&[], &table));
	assert_eq!(table.reaped_list(), [101]);
	assert_eq!(table.call_list().len(), 1);
}

#[test]
fn launcher_that_is_not_reaped_yet_is_left_to_its_owner() {
	let launcher = live(LAUNCHER, OWN_SESSION, LAUNCHER);
	let orphan = live(101, OWN_SESSION, LAUNCHER);
	let table =
		FakeProcessTable::new(&[launcher, orphan]).adopting(&[ended(launcher), ended(orphan)]);
	SessionSweep::new(LAUNCHER).kill_in(false, &table);
	assert_eq!(table.reaped_list(), [101]);
}

#[test]
fn program_that_adopts_no_orphan_reaps_nothing() {
	let table = FakeProcessTable::new(&[live(101, 1, LAUNCHER)]);
	assert!(SessionSweep::new(LAUNCHER).may_have_left(&[], &table));
	SessionSweep::new(LAUNCHER).kill_in(true, &table);
	assert_eq!(table.killed_list(), [101]);
	assert_eq!(table.reaped_list(), Vec::<u32>::new());
}

#[test]
fn daemon_in_a_told_session_is_found_with_its_children() {
	let process_list = [
		live(201, OWN_SESSION, 201),
		live(202, 201, 201),
		live(OTHER_LAUNCHER, OWN_SESSION, OTHER_LAUNCHER),
	];
	let table = FakeProcessTable::new(&process_list).adopting(&process_list.map(running));
	let mut sweep = SessionSweep::new(LAUNCHER);
	assert!(!sweep.may_have_left(&[], &table));
	assert!(!sweep.may_have_left(&[OWN_SESSION], &table));
	assert!(sweep.may_have_left(&[201], &table));
	assert_eq!(
		sweep.leftover_in(&table.process_list(), &table),
		[201, 202].map(|pid| Leftover {
			name: format!("process {pid}").into(),
			pid,
		})
	);
	sweep.kill_in(true, &table);
	assert_eq!(table.killed_list(), [202, 201]);
}

#[test]
fn killed_daemon_and_the_child_it_never_reaped_are_reaped_once_they_ended() {
	let daemon = live(201, OWN_SESSION, 201);
	let table = FakeProcessTable::new(&[daemon])
		.adopting(&[running(daemon), ended(live(202, OWN_SESSION, 201))]);
	let mut sweep = SessionSweep::new(LAUNCHER);
	assert!(sweep.may_have_left(&[201], &table));
	sweep.kill_in(true, &table);
	assert_eq!(table.reaped_list(), [201, 202]);
}

#[test]
fn ended_child_of_a_session_seen_on_the_way_is_reaped_and_one_of_the_caller_is_not() {
	let process_list = [
		live(101, OWN_SESSION, LAUNCHER),
		live(201, 101, 201),
		live(202, 101, OWN_SESSION),
	];
	let table = FakeProcessTable::new(&process_list).adopting(&[
		ended(live(203, OWN_SESSION, 201)),
		ended(live(204, OWN_SESSION, OWN_SESSION)),
	]);
	SessionSweep::new(LAUNCHER).kill_in(true, &table);
	assert_eq!(table.reaped_list(), [203]);
}
