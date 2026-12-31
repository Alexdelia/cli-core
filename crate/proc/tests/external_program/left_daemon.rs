use std::fs;
use std::path::Path;
use std::time::Duration;

use proc::{BoundedRun, RunBound};
use rustix::process::{getpid, set_child_subreaper};
use ui::label;

use crate::process_exit::state;
use crate::real_session::{bash, real_session};

const DAEMON_ENV: &str = "DAEMON_FILE";
const MARK_ENV: &str = "MARK_FILE";

pub(crate) struct LeftDaemon {
	pub elapsed: Duration,
	pub mark: Option<String>,
	pub pid: u32,
	pub run: BoundedRun,
}

impl LeftDaemon {
	pub(crate) fn is_gone(&self) -> bool {
		self.state().is_none()
	}

	pub(crate) fn state(&self) -> Option<char> {
		state(i32::try_from(self.pid).unwrap())
	}
}

pub(crate) fn adopt_orphan() {
	set_child_subreaper(Some(getpid())).unwrap();
}

pub(crate) fn left_by(script: &str, is_told: bool, bound: RunBound<'_>) -> LeftDaemon {
	adopt_orphan();
	let tmp = tempfile::tempdir().unwrap();
	let daemon_file = tmp.path().join("daemon");
	let mark_file = tmp.path().join("mark");
	let session_list = || -> Vec<u32> {
		written_pid(&daemon_file)
			.filter(|_| is_told)
			.into_iter()
			.collect()
	};
	let run = real_session(async |session| {
		let ending = RunBound {
			ends_leftover: true,
			session_list: Some(&session_list),
			..bound
		};
		let program = bash(script)
			.env(DAEMON_ENV, &daemon_file)
			.env(MARK_ENV, &mark_file);
		session
			.run_bounded(label!("bash"), None, program, ending)
			.await
			.unwrap()
	});
	LeftDaemon {
		elapsed: run.elapsed,
		mark: fs::read_to_string(&mark_file).ok(),
		pid: written_pid(&daemon_file).unwrap(),
		run: run.value,
	}
}

fn written_pid(file: &Path) -> Option<u32> {
	fs::read_to_string(file).ok()?.trim().parse().ok()
}
