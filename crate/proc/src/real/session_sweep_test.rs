use std::cell::{Cell, RefCell};

use rustix::io::Errno;

use super::live_process::{LiveProcess, ProcessIdentity};
use super::session_sweep::{PASS_LIMIT, SessionSweep};
use crate::test_support::trace_recorder::recorded_under_trace;

const LAUNCHER: u32 = 100;
const OWN_SESSION: u32 = 10;

struct FakeSystem {
	killed_list: RefCell<Vec<u32>>,
	process_list: RefCell<Vec<LiveProcess>>,
}

impl FakeSystem {
	fn killed_by(self, sweep: &mut SessionSweep, launcher_reaped: bool) -> Vec<u32> {
		sweep.kill_with(
			launcher_reaped,
			|| self.process_list.borrow().clone(),
			|identity| {
				self.killed_list.borrow_mut().push(identity.pid);
				self.process_list
					.borrow_mut()
					.retain(|process| process.identity != identity);
				Ok(())
			},
		);
		self.killed_list.into_inner()
	}

	fn new(process_list: &[LiveProcess]) -> Self {
		Self {
			killed_list: RefCell::default(),
			process_list: RefCell::new(process_list.to_vec()),
		}
	}
}

const fn live(pid: u32, parent: u32, session: u32) -> LiveProcess {
	started_at(1, pid, parent, session)
}

const fn started_at(start_time: u64, pid: u32, parent: u32, session: u32) -> LiveProcess {
	LiveProcess {
		identity: ProcessIdentity { pid, start_time },
		parent,
		session,
	}
}

fn killed(process_list: &[LiveProcess], launcher_reaped: bool) -> Vec<u32> {
	FakeSystem::new(process_list).killed_by(&mut SessionSweep::new(LAUNCHER), launcher_reaped)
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
	assert_eq!(killed(&process_list, false), [LAUNCHER, 201, 202, 203]);
}

#[test]
fn forked_launcher_leads_to_the_session_of_its_child() {
	let process_list = [
		live(LAUNCHER, OWN_SESSION, OWN_SESSION),
		live(101, LAUNCHER, 101),
		live(102, 1, 101),
	];
	assert_eq!(killed(&process_list, false), [LAUNCHER, 101, 102]);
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
fn session_made_between_two_passes_is_found() {
	let mut sweep = SessionSweep::new(LAUNCHER);
	let pass_list = RefCell::new(vec![
		vec![live(101, 1, LAUNCHER)],
		vec![live(LAUNCHER, OWN_SESSION, OWN_SESSION)],
	]);
	let killed_list = RefCell::new(Vec::new());
	sweep.kill_with(
		false,
		|| pass_list.borrow_mut().pop().unwrap_or_default(),
		|identity| {
			killed_list.borrow_mut().push(identity.pid);
			Ok(())
		},
	);
	assert_eq!(killed_list.into_inner(), [LAUNCHER, 101]);
}

#[test]
fn session_id_taken_by_a_new_process_is_left_alone() {
	let stranger_list = [live(LAUNCHER, 1, LAUNCHER), live(101, LAUNCHER, LAUNCHER)];
	assert_eq!(killed(&stranger_list, true), Vec::<u32>::new());
}

#[test]
fn noted_descendant_is_killed_after_its_parent_left() {
	let mut sweep = SessionSweep::new(LAUNCHER);
	let daemon = started_at(5, 202, LAUNCHER, 202);
	let before = [live(LAUNCHER, OWN_SESSION, LAUNCHER), daemon];
	let survived = |_| Err(Errno::PERM);
	sweep.kill_with(false, || before.to_vec(), survived);
	let after = [
		started_at(5, 202, 1, 202),
		started_at(6, 203, 202, 202),
		started_at(6, 204, 1, 204),
	];
	assert_eq!(
		FakeSystem::new(&after).killed_by(&mut sweep, true),
		[202, 203]
	);
}

#[test]
fn noted_pid_reused_by_a_later_process_is_left_alone() {
	let mut sweep = SessionSweep::new(LAUNCHER);
	let before = [
		live(LAUNCHER, OWN_SESSION, LAUNCHER),
		live(202, LAUNCHER, 202),
	];
	let survived = |_| Err(Errno::PERM);
	sweep.kill_with(false, || before.to_vec(), survived);
	let after = [
		started_at(9, 202, 1, 202),
		started_at(9, LAUNCHER, 1, LAUNCHER),
	];
	assert_eq!(
		FakeSystem::new(&after).killed_by(&mut sweep, true),
		Vec::<u32>::new()
	);
}

#[test]
fn process_that_cannot_be_killed_ends_the_sweep_after_the_last_pass() {
	let attempt_list = RefCell::new(Vec::new());
	let message_list = recorded_under_trace(|| {
		SessionSweep::new(LAUNCHER).kill_with(
			true,
			|| vec![live(101, 1, LAUNCHER)],
			|identity| {
				attempt_list.borrow_mut().push(identity.pid);
				Err(Errno::PERM)
			},
		);
	});
	assert_eq!(attempt_list.into_inner(), [101; PASS_LIMIT]);
	assert_eq!(message_list, Vec::<String>::new());
}

#[test]
fn process_forked_while_freezing_is_frozen_then_killed_after_its_parent_left() {
	let mut sweep = SessionSweep::new(LAUNCHER);
	let leader = live(LAUNCHER, OWN_SESSION, LAUNCHER);
	let escaping = live(202, LAUNCHER, 202);
	let pass_count = Cell::new(0_u32);
	let frozen_list = RefCell::new(Vec::new());
	sweep.freeze_with(
		false,
		|| {
			pass_count.set(pass_count.get() + 1);
			if pass_count.get() == 1 {
				vec![leader]
			} else {
				vec![leader, escaping]
			}
		},
		|identity| {
			frozen_list.borrow_mut().push(identity.pid);
			Ok(())
		},
	);
	assert_eq!(frozen_list.into_inner(), [LAUNCHER, 202]);
	assert_eq!(pass_count.get(), 3);
	assert_eq!(
		FakeSystem::new(&[live(202, 1, 202)]).killed_by(&mut sweep, true),
		[202]
	);
}

#[test]
fn freezing_an_endless_fork_ends_after_the_last_pass() {
	let pass_count = Cell::new(0_u32);
	SessionSweep::new(LAUNCHER).freeze_with(
		false,
		|| {
			pass_count.set(pass_count.get() + 1);
			vec![live(200 + pass_count.get(), 1, LAUNCHER)]
		},
		|_| Ok(()),
	);
	assert_eq!(usize::try_from(pass_count.get()).unwrap(), PASS_LIMIT);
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
