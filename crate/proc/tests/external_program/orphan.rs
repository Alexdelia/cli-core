use std::ffi::OsString;
use std::fs;
use std::time::Duration;

use proc::{BoundedRun, End, Leftover, RunBound};
use rustix::process::getpid;
use tokio::process::Command;
use ui::{ChildExit, TaskOutcome, label};

use crate::left_daemon::adopt_orphan;
use crate::process_exit::state;
use crate::real_session::{bash, program_on_path, real_session};

const CROWD_SCRIPT: &str = "for _ in {1..100}; do (sleep 100 >/dev/null 2>&1 &); done; for _ in {1..20}; do (sleep 0 &); done";
const CROWD_SIZE: usize = 100;
const DAEMON: &str = "sleep 100 >/dev/null 2>&1";
const DAEMON_ENV: &str = "DAEMON_FILE";
const DAEMON_HOLDING_THE_OUTPUT: &str = "sleep 100";
const DAEMON_IN_ITS_OWN_SESSION: &str = "setsid sleep 100 >/dev/null 2>&1";

const UNTIL_IT_SLEEPS: &str = "until read -r name <\"/proc/$!/comm\" && [ \"$name\" = sleep ] || ((SECONDS >= 30)); do :; done";

struct Ended {
	daemon: u32,
	run: BoundedRun,
}

fn ended(command: &str, is_told: bool, grace: Duration) -> Ended {
	adopt_orphan();
	let tmp = tempfile::tempdir().unwrap();
	let file = tmp.path().join("daemon");
	let daemon = || -> u32 { fs::read_to_string(&file).unwrap().trim().parse().unwrap() };
	let script = format!("({command} & echo $! >\"$DAEMON_FILE\"; {UNTIL_IT_SLEEPS})");
	let session_list = || {
		if is_told { vec![daemon()] } else { Vec::new() }
	};
	let run = real_session(async |session| {
		let bound = RunBound {
			ends_leftover: true,
			grace: Some(grace),
			session_list: Some(&session_list),
			..RunBound::default()
		};
		session
			.run_bounded(
				label!("bash"),
				None,
				bash(&script).env(DAEMON_ENV, &file),
				bound,
			)
			.await
			.unwrap()
	});
	Ended {
		daemon: daemon(),
		run: run.value,
	}
}

fn sleep_of(pid: u32) -> Leftover {
	Leftover {
		name: OsString::from("sleep"),
		pid,
	}
}

fn is_gone(pid: u32) -> bool {
	state(i32::try_from(pid).unwrap()).is_none()
}

#[test]
fn process_left_behind_is_told_ended_and_reaped() {
	for (script, is_told) in [
		(DAEMON, false),
		(DAEMON_HOLDING_THE_OUTPUT, false),
		(DAEMON_IN_ITS_OWN_SESSION, true),
	] {
		let Ended { daemon, run } = ended(script, is_told, Duration::ZERO);
		assert_eq!(run.leftover_list, [sleep_of(daemon)], "{script}");
		assert_eq!(run.finished.outcome, TaskOutcome::Passed, "{script}");
		assert_eq!(run.stop, None, "{script}");
		assert!(
			is_gone(daemon),
			"{script}: {state:?}",
			state = state(i32::try_from(daemon).unwrap())
		);
	}
}

#[test]
fn orphan_ended_by_the_first_stop_is_not_waited_for() {
	let Ended { daemon, run } = ended(DAEMON_HOLDING_THE_OUTPUT, false, Duration::from_mins(1));
	assert_eq!(run.leftover_list, [sleep_of(daemon)]);
	assert_eq!(run.finished.outcome, TaskOutcome::Passed);
	assert!(is_gone(daemon));
}

#[test]
fn crowd_of_orphans_leaves_no_process_and_no_ended_child() {
	adopt_orphan();
	let run = real_session(async |session| {
		let bound = RunBound {
			ends_leftover: true,
			..RunBound::default()
		};
		session
			.run_bounded(label!("bash"), None, bash(CROWD_SCRIPT), bound)
			.await
			.unwrap()
	});
	let left_count = run.value.leftover_list.len();
	assert!(left_count >= CROWD_SIZE, "{left_count}");
	let own = getpid().as_raw_nonzero();
	let child_list = fs::read_dir(format!("/proc/{own}/task"))
		.unwrap()
		.flatten()
		.map(|thread| fs::read_to_string(thread.path().join("children")).unwrap_or_default())
		.collect::<String>();
	assert_eq!(child_list, "");
}

#[test]
fn end_of_another_command_is_never_taken() {
	adopt_orphan();
	let run = real_session(async |session| {
		let mut other = Command::new(program_on_path("bash"))
			.args(["-c", "exit 7"])
			.spawn()
			.unwrap();
		let bound = || RunBound {
			ends_leftover: true,
			..RunBound::default()
		};
		let (first, second) = tokio::join!(
			session.run_bounded(
				label!("first"),
				None,
				bash("(sleep 100 >/dev/null 2>&1 &); exit 3"),
				bound()
			),
			session.run_bounded(label!("second"), None, bash("exit 4"), bound()),
		);
		(
			other.wait().await.unwrap().code(),
			first.unwrap().finished.end,
			second.unwrap().finished.end,
		)
	});
	let exited = |code| End::Exited(Some(ChildExit::Code(code)));
	assert_eq!(run.value, (Some(7_i32), exited(3_i32), exited(4_i32)));
}
