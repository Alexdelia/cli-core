use std::process;

use rustix::io::Errno;
use rustix::process::{Pid, Signal, getppid, getsid};

use super::live_process::{LiveProcess, ProcessIdentity, live_process_list, signal_process};
use crate::live_start_time;

const ABOVE_PID_MAX: u32 = 1 << 22;

fn stat(state: &str, parent: &str, session: &str) -> String {
	format!("42 (a) 1 (b) {state} {parent} 41 {session} 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 77 0 0")
}

#[test]
fn parent_group_and_session_are_read_after_the_last_parenthesis() {
	assert_eq!(
		LiveProcess::parse(42, &stat("S", "7", "9")),
		Some(LiveProcess {
			group: 41,
			identity: ProcessIdentity {
				pid: 42,
				start_time: 77,
			},
			parent: 7,
			session: 9,
		})
	);
}

#[test]
fn ended_or_malformed_process_is_not_live() {
	for text in [
		stat("Z", "7", "9"),
		stat("S", "x", "9"),
		"42 (a) S 7 x 9 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 77".to_owned(),
		stat("S", "7", "x"),
		"garbage".to_owned(),
		"42 (a) S".to_owned(),
		"42 (a) S 7".to_owned(),
		"42 (a) S 7 41".to_owned(),
		"42 (a) S 7 41 9".to_owned(),
	] {
		assert_eq!(LiveProcess::parse(42, &text), None, "{text}");
	}
}

#[test]
fn own_process_is_listed_with_its_parent_and_session() {
	let own = live_process_list()
		.into_iter()
		.find(|entry| entry.identity.pid == process::id())
		.unwrap();
	assert_eq!(
		Some(own.identity.start_time),
		live_start_time(process::id())
	);
	let raw = |pid: Option<Pid>| pid.map_or(0, |known| u32::try_from(known.as_raw_pid()).unwrap());
	assert_eq!(own.parent, raw(getppid()));
	assert_eq!(own.session, raw(getsid(None).ok()));
}

#[test]
fn live_process_is_signalled() {
	let own = ProcessIdentity {
		pid: process::id(),
		start_time: live_start_time(process::id()).unwrap(),
	};
	assert_eq!(signal_process(own, Signal::CONT), Ok(()));
}

#[test]
fn reused_pid_is_never_signalled() {
	let own = live_start_time(process::id()).unwrap();
	for identity in [
		ProcessIdentity {
			pid: process::id(),
			start_time: own.saturating_add(1),
		},
		ProcessIdentity {
			pid: ABOVE_PID_MAX,
			start_time: own,
		},
		ProcessIdentity {
			pid: 0,
			start_time: own,
		},
	] {
		assert!(matches!(
			signal_process(identity, Signal::KILL),
			Err(Errno::SRCH | Errno::INVAL)
		));
	}
}
