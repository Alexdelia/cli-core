use super::live_process::LiveProcess;
use super::session_sweep::{PASS_LIMIT, SessionSweep};
use crate::test_support::fake_process_table::{
	FakeProcessTable, OWN_SESSION, TableCall, live, started_at,
};
use crate::test_support::trace_recorder::recorded_under_trace;

const LAUNCHER: u32 = 100;

fn killed_by(
	sweep: &mut SessionSweep,
	process_list: &[LiveProcess],
	launcher_reaped: bool,
) -> Vec<u32> {
	let table = FakeProcessTable::new(process_list);
	sweep.kill_in(launcher_reaped, &table);
	table.killed_list()
}

fn killed(process_list: &[LiveProcess], launcher_reaped: bool) -> Vec<u32> {
	killed_by(
		&mut SessionSweep::new(LAUNCHER),
		process_list,
		launcher_reaped,
	)
}

fn sweep_that_killed_nothing_of(process_list: &[LiveProcess]) -> SessionSweep {
	let mut sweep = SessionSweep::new(LAUNCHER);
	sweep.kill_in(
		false,
		&FakeProcessTable::new(process_list).refusing_signal(),
	);
	sweep
}

#[test]
fn member_of_the_session_is_killed_and_a_stranger_is_not() {
	let process_list = [
		live(OWN_SESSION, 1, OWN_SESSION),
		live(101, 1, LAUNCHER),
		live(102, OWN_SESSION, OWN_SESSION),
	];
	assert_eq!(killed(&process_list, true), [101]);
}

#[test]
fn descendant_in_another_session_is_killed_with_its_parent() {
	let process_list = [
		live(203, 202, 202),
		live(LAUNCHER, OWN_SESSION, LAUNCHER),
		live(201, LAUNCHER, LAUNCHER),
		live(202, 201, 202),
		live(204, 1, 204),
	];
	assert_eq!(killed(&process_list, false), [203, 202, 201, LAUNCHER]);
}

#[test]
fn forked_launcher_leads_to_the_session_of_its_child() {
	let process_list = [
		live(LAUNCHER, OWN_SESSION, OWN_SESSION),
		live(101, LAUNCHER, 101),
		live(102, 1, 101),
	];
	assert_eq!(killed(&process_list, false), [102, 101, LAUNCHER]);
}

#[test]
fn launcher_without_its_session_is_killed_alone() {
	let process_list = [
		live(LAUNCHER, OWN_SESSION, OWN_SESSION),
		live(101, OWN_SESSION, OWN_SESSION),
	];
	assert_eq!(killed(&process_list, false), [LAUNCHER]);
}

#[test]
fn session_made_between_two_kills_is_found() {
	let mut sweep = SessionSweep::new(LAUNCHER);
	let launcher = live(LAUNCHER, OWN_SESSION, OWN_SESSION);
	assert_eq!(killed_by(&mut sweep, &[launcher], false), [LAUNCHER]);
	assert_eq!(
		killed_by(&mut sweep, &[live(101, 1, LAUNCHER)], false),
		[101]
	);
}

#[test]
fn session_id_taken_by_a_new_process_is_left_alone() {
	let stranger_list = [live(LAUNCHER, 1, LAUNCHER), live(101, LAUNCHER, LAUNCHER)];
	assert_eq!(killed(&stranger_list, true), Vec::<u32>::new());
}

#[test]
fn noted_descendant_is_killed_after_its_parent_left() {
	let daemon = started_at(5, 202, LAUNCHER, 202);
	let before = [live(LAUNCHER, OWN_SESSION, LAUNCHER), daemon];
	let mut sweep = sweep_that_killed_nothing_of(&before);
	let after = [
		started_at(5, 202, 1, 202),
		started_at(6, 203, 202, 202),
		started_at(6, 204, 1, 204),
	];
	assert_eq!(killed_by(&mut sweep, &after, true), [203, 202]);
}

#[test]
fn noted_pid_reused_by_a_later_process_is_left_alone() {
	let before = [
		live(LAUNCHER, OWN_SESSION, LAUNCHER),
		live(202, LAUNCHER, 202),
	];
	let mut sweep = sweep_that_killed_nothing_of(&before);
	let after = [
		started_at(9, 202, 1, 202),
		started_at(9, LAUNCHER, 1, LAUNCHER),
	];
	assert_eq!(killed_by(&mut sweep, &after, true), Vec::<u32>::new());
}

#[test]
fn process_that_cannot_be_killed_ends_the_sweep_after_the_last_pass() {
	let table = FakeProcessTable::new(&[live(101, 1, LAUNCHER)]).refusing_signal();
	let message_list = recorded_under_trace(|| {
		SessionSweep::new(LAUNCHER).kill_in(true, &table);
	});
	assert_eq!(table.killed_list(), [101; PASS_LIMIT]);
	assert_eq!(message_list, Vec::<String>::new());
}

#[test]
fn child_forked_after_the_list_was_read_is_killed_with_its_parent() {
	let leader = live(LAUNCHER, OWN_SESSION, LAUNCHER);
	let noted = live(201, LAUNCHER, LAUNCHER);
	let stranger = live(203, 1, 203);
	let table = FakeProcessTable::new(&[leader, noted, stranger])
		.forking(&[noted, live(202, LAUNCHER, 202)]);
	SessionSweep::new(LAUNCHER).kill_in(false, &table);
	assert_eq!(table.killed_list(), [202, 201, LAUNCHER]);
}

#[test]
fn slow_list_of_every_process_is_never_read_while_the_tree_is_stopped() {
	let leader = live(LAUNCHER, OWN_SESSION, LAUNCHER);
	let table =
		FakeProcessTable::new(&[leader]).forking(&[live(201, LAUNCHER, 201), live(202, 201, 202)]);
	SessionSweep::new(LAUNCHER).kill_in(false, &table);
	assert_eq!(
		table.call_list(),
		[
			TableCall::List,
			TableCall::Stop(LAUNCHER),
			TableCall::Stop(201),
			TableCall::Stop(202),
			TableCall::KillGroup(202),
			TableCall::KillGroup(201),
			TableCall::KillGroup(LAUNCHER),
			TableCall::Kill(202),
			TableCall::Kill(201),
			TableCall::Kill(LAUNCHER),
			TableCall::List,
		]
	);
}

#[test]
fn killed_process_that_nobody_reaped_yet_is_not_killed_again() {
	let mut sweep = SessionSweep::new(LAUNCHER);
	let process_list = [live(LAUNCHER, OWN_SESSION, LAUNCHER)];
	assert_eq!(killed_by(&mut sweep, &process_list, false), [LAUNCHER]);
	assert_eq!(
		killed_by(&mut sweep, &process_list, false),
		Vec::<u32>::new()
	);
}

#[test]
fn killed_process_list_is_a_debug_record() {
	let message_list = recorded_under_trace(|| {
		assert_eq!(killed(&[live(101, 1, LAUNCHER)], true), [101]);
	});
	assert_eq!(
		message_list,
		["killed what was left of the session pid_list={101}"]
	);
}
