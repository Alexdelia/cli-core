use std::process;

use rustix::io::Errno;
use rustix::process::{Pid, Signal, getsid};

use super::live_process::{LiveProcess, ProcessIdentity};
use super::process_table::{LiveTable, ProcessTable as _, Sighting, group_leader};
use crate::live_start_time;

const ABOVE_PID_MAX: u32 = 1 << 22;

fn started_later(process: &LiveProcess) -> ProcessIdentity {
	ProcessIdentity {
		start_time: process.identity.start_time.saturating_add(1),
		..process.identity
	}
}

#[test]
fn process_without_a_child_has_none() {
	assert_eq!(LiveTable.child_list(process::id()), []);
	assert_eq!(LiveTable.child_list(ABOVE_PID_MAX), []);
}

#[test]
fn running_process_is_seen_and_is_not_stopped() {
	let own = LiveProcess::read(process::id()).unwrap();
	assert_eq!(
		LiveTable.sight(own.identity),
		Some(Sighting {
			process: own,
			stopped: false,
		})
	);
}

#[test]
fn gone_process_and_reused_pid_are_not_seen() {
	let own = LiveProcess::read(process::id()).unwrap();
	let gone = ProcessIdentity {
		pid: ABOVE_PID_MAX,
		..own.identity
	};
	assert_eq!(LiveTable.sight(gone), None);
	assert_eq!(LiveTable.sight(started_later(&own)), None);
}

#[test]
fn session_of_the_caller_is_its_own() {
	let session = u32::try_from(getsid(None).unwrap().as_raw_pid()).unwrap();
	assert_eq!(LiveTable.caller_session(), Some(session));
}

#[test]
fn group_of_init_has_no_leader_to_signal() {
	assert_eq!(group_leader(1), None);
	assert_eq!(group_leader(0), None);
	assert_eq!(group_leader(2), Pid::from_raw(2));
}

#[test]
fn group_that_does_not_exist_is_not_killed() {
	for group in [0, ABOVE_PID_MAX, u32::MAX] {
		assert_eq!(LiveTable.kill_group(group), Err(Errno::SRCH));
	}
}

#[test]
fn reused_pid_is_neither_stopped_nor_killed() {
	let start_time = live_start_time(process::id()).unwrap();
	let later = ProcessIdentity {
		pid: process::id(),
		start_time: start_time.saturating_add(1),
	};
	for signal in [Signal::STOP, Signal::KILL] {
		assert_eq!(LiveTable.signal(later, signal), Err(Errno::SRCH));
	}
}

#[test]
fn name_belongs_to_the_process_that_was_asked_for() {
	let own = LiveProcess::read(process::id()).unwrap();
	assert!(
		LiveTable
			.name(own.identity)
			.is_some_and(|name| !name.is_empty())
	);
	assert_eq!(LiveTable.name(started_later(&own)), None);
	let gone = ProcessIdentity {
		pid: ABOVE_PID_MAX,
		..own.identity
	};
	assert_eq!(LiveTable.name(gone), None);
}

#[test]
fn group_of_a_reused_pid_is_not_asked_to_stop() {
	let own = LiveProcess::read(process::id()).unwrap();
	let later = LiveProcess {
		identity: started_later(&own),
		..own
	};
	assert_eq!(LiveTable.terminate_group_of(&later), Err(Errno::SRCH));
	let moved = LiveProcess {
		group: ABOVE_PID_MAX,
		..own
	};
	assert_eq!(LiveTable.terminate_group_of(&moved), Err(Errno::SRCH));
}
