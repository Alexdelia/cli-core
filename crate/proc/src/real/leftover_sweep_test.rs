use super::live_process::LiveProcess;
use super::own_child::OwnChild;
use super::process_table::ProcessTable as _;
use super::session_sweep::SessionSweep;
use crate::runner::Leftover;
use crate::test_support::fake_process_table::{
	FakeProcessTable, OWN_SESSION, TableCall, live, started_at,
};

const LAUNCHER: u32 = 100;

fn sweep_after_a_look(table: &FakeProcessTable) -> (SessionSweep, Vec<Leftover>) {
	let mut sweep = SessionSweep::new(LAUNCHER);
	let leftover_list = sweep.leftover_in(&table.process_list(), table);
	(sweep, leftover_list)
}

fn pid_list_at_a_second_look(before: &[LiveProcess], after: &[LiveProcess]) -> Vec<u32> {
	let (mut sweep, _leftover_list) = sweep_after_a_look(&FakeProcessTable::new(before));
	let table = FakeProcessTable::new(after);
	sweep
		.leftover_in(&table.process_list(), &table)
		.into_iter()
		.map(|leftover| leftover.pid)
		.collect()
}

#[test]
fn process_that_ended_before_its_name_is_read_is_not_told() {
	let table = FakeProcessTable::new(&[live(101, 1, LAUNCHER), live(102, 1, LAUNCHER)])
		.ending_before_the_name(&[102]);
	let (_sweep, leftover_list) = sweep_after_a_look(&table);
	assert_eq!(
		leftover_list,
		[Leftover {
			name: "process 101".into(),
			pid: 101,
		}]
	);
}

#[test]
fn last_process_that_ended_before_its_name_is_read_is_reaped() {
	let process = live(101, OWN_SESSION, LAUNCHER);
	let table = FakeProcessTable::new(&[process])
		.adopting(&[OwnChild {
			has_ended: true,
			process,
		}])
		.ending_before_the_name(&[101]);
	let (_sweep, leftover_list) = sweep_after_a_look(&table);
	assert_eq!(leftover_list, []);
	assert_eq!(table.reaped_list(), [101]);
}

#[test]
fn group_beside_the_one_of_the_command_is_asked_once_to_stop() {
	let table = FakeProcessTable::new(&[
		live(101, 1, LAUNCHER),
		live(201, 101, 201),
		live(202, 201, 201),
	]);
	let (mut sweep, _leftover_list) = sweep_after_a_look(&table);
	assert!(!sweep.is_still_stopping_in(&table));
	assert!(sweep.terminate_in(&table));
	assert!(sweep.terminate_in(&table));
	assert_eq!(
		table.call_list(),
		[TableCall::List, TableCall::TerminateGroup(201)]
	);
	assert!(sweep.is_still_stopping_in(&table));
	assert!(!sweep.is_still_stopping_in(&FakeProcessTable::new(&[])));
}

#[test]
fn group_in_the_session_of_the_caller_is_never_asked_to_stop() {
	let stranger_group = LiveProcess {
		group: 7,
		..live(202, 101, OWN_SESSION)
	};
	let table = FakeProcessTable::new(&[live(101, 1, LAUNCHER), stranger_group]);
	let (mut sweep, _leftover_list) = sweep_after_a_look(&table);
	assert!(!sweep.terminate_in(&table));
	assert_eq!(table.call_list(), [TableCall::List]);
}

#[test]
fn leftover_that_refuses_the_stop_is_not_waited_for() {
	let table = FakeProcessTable::new(&[live(201, 1, LAUNCHER), live(202, 201, 202)]);
	let (mut sweep, _leftover_list) = sweep_after_a_look(&table);
	let refusing = FakeProcessTable::new(&[live(202, 201, 202)]).refusing_signal();
	assert!(!sweep.terminate_in(&refusing));
	assert!(!sweep.is_still_stopping_in(&refusing));
}

#[test]
fn orphan_of_a_session_seen_before_is_found_after_its_parent_ended() {
	let before = [live(101, 1, LAUNCHER), live(201, 101, 201)];
	let after = [
		started_at(2, 202, 1, 201),
		started_at(2, 203, 1, OWN_SESSION),
	];
	assert_eq!(pid_list_at_a_second_look(&before, &after), [202]);
}

#[test]
fn session_id_seen_before_and_taken_by_a_later_process_is_left_alone() {
	let before = [live(101, 1, LAUNCHER), live(201, 101, 201)];
	let after = [started_at(9, 201, 1, 201), started_at(9, 202, 201, 201)];
	assert_eq!(
		pid_list_at_a_second_look(&before, &after),
		Vec::<u32>::new()
	);
}

#[test]
fn group_that_ends_at_once_was_still_asked_to_stop() {
	let table = FakeProcessTable::new(&[live(201, 1, LAUNCHER), live(202, 201, 202)]);
	let (mut sweep, _leftover_list) = sweep_after_a_look(&table);
	let ended = FakeProcessTable::new(&[]);
	assert!(sweep.terminate_in(&ended));
	assert!(!sweep.is_still_stopping_in(&ended));
}
