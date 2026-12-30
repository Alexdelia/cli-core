use super::own_child::OwnChild;
use super::process_table::ProcessTable as _;
use super::session_sweep::SessionSweep;
use crate::runner::Leftover;
use crate::test_support::fake_process_table::{FakeProcessTable, OWN_SESSION, TableCall, live};

const LAUNCHER: u32 = 100;

fn sweep_after_a_look(table: &FakeProcessTable) -> (SessionSweep, Vec<Leftover>) {
	let mut sweep = SessionSweep::new(LAUNCHER);
	let leftover_list = sweep.leftover_in(&table.process_list(), table);
	(sweep, leftover_list)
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
fn only_a_leftover_out_of_the_group_is_stopped_by_its_id() {
	let table = FakeProcessTable::new(&[live(101, 1, LAUNCHER), live(201, 101, 201)]);
	let (mut sweep, _leftover_list) = sweep_after_a_look(&table);
	assert!(!sweep.is_still_stopping_in(&table));
	assert!(sweep.terminate_in(&table));
	assert_eq!(
		table.call_list(),
		[TableCall::List, TableCall::Terminate(201)]
	);
	assert!(sweep.is_still_stopping_in(&table));
	assert!(!sweep.is_still_stopping_in(&FakeProcessTable::new(&[])));
}

#[test]
fn leftover_that_refuses_the_stop_is_not_waited_for() {
	let table = FakeProcessTable::new(&[live(201, 1, LAUNCHER), live(202, 201, 202)]);
	let (mut sweep, _leftover_list) = sweep_after_a_look(&table);
	let refusing = FakeProcessTable::new(&[live(202, 201, 202)]).refusing_signal();
	assert!(!sweep.terminate_in(&refusing));
	assert!(!sweep.is_still_stopping_in(&refusing));
}
