use std::cell::RefCell;
use std::os::unix::fs::symlink;

use proc::{BoundedRun, RunBound, RunHook, RunStop, terminate_pid};
use tokio::sync::Notify;
use ui::{ChildLine, TaskOutcome, label};

use crate::child_line::WELL_UNDER_GRACE;
use crate::process_exit::{TOKEN_NAME, pid_list, survivor_list, token_survivor_list};
use crate::real_session::{RealRun, bash, program_on_path, real_session};
use crate::replaced_launcher::{LauncherStyle, inner_marker, passes_behind};

const MISSING_TEST: &str = "session_leftover::stop_and_drop_without_a_launcher";
const NAME_BYTE_LIMIT: usize = 15;
const OWN_GROUP: &str = "set -m; bash -c 'echo $$; exec sleep 100' & wait";
const OWN_SESSION: &str = "setsid bash -c 'echo $$; exec sleep 100' & wait";
const NESTED_SESSION: &str =
	"setsid bash -c 'setsid bash -c \"echo \\$\\$; exec sleep 100\" & wait' & wait";
const EARLY_TEST: &str = "session_leftover::stop_and_drop_before_the_session_exists";
const FORKING_TEST: &str = "session_leftover::stop_and_drop_behind_a_forking_launcher";

fn stopped_once_printing(token: &str, script: &str) -> RealRun<BoundedRun> {
	real_session(async |session| {
		let ready = Notify::new();
		let line = |_: &ChildLine| ready.notify_one();
		let bound = RunBound {
			hook: RunHook {
				line: &line,
				..RunHook::default()
			},
			stopped: Some(Box::pin(ready.notified())),
			..RunBound::default()
		};
		let program = bash(script).env(TOKEN_NAME, token);
		session
			.run_bounded(label!("bash"), None, program, bound)
			.await
			.unwrap()
	})
}

fn dropped_once_printing(token: &str, script: &str) -> bool {
	real_session(async |session| {
		let ready = Notify::new();
		let line = |_: &ChildLine| ready.notify_one();
		let hook = RunHook {
			line: &line,
			..RunHook::default()
		};
		let program = bash(script).env(TOKEN_NAME, token);
		tokio::select! {
			_finished = session.run_hooked(label!("bash"), None, program, hook) => false,
			() = ready.notified() => true,
		}
	})
	.value
}

fn token(tmp: &tempfile::TempDir) -> String {
	tmp.path().display().to_string()
}

#[test]
fn stop_leaves_no_process_out_of_the_group() {
	for script in [OWN_GROUP, OWN_SESSION, NESTED_SESSION] {
		let tmp = tempfile::tempdir().unwrap();
		let token = token(&tmp);
		let run = stopped_once_printing(&token, script);
		assert_eq!(token_survivor_list(&token), Vec::<i32>::new(), "{script}");
		assert_eq!(run.value.stop, Some(RunStop::Stopped));
		assert_eq!(run.value.finished.outcome, TaskOutcome::Skipped);
		assert!(run.elapsed < WELL_UNDER_GRACE, "{script}");
	}
}

#[test]
fn process_whose_name_is_cut_inside_a_character_is_not_left() {
	let tmp = tempfile::tempdir().unwrap();
	let token = token(&tmp);
	let name = format!("{prefix}\u{e9}", prefix = "a".repeat(NAME_BYTE_LIMIT - 1));
	let daemon = tmp.path().join(name);
	symlink(program_on_path("bash"), &daemon).unwrap();
	let script = format!(
		"setsid '{path}' -c 'echo $$; sleep 100; :' & wait",
		path = daemon.display()
	);
	let run = stopped_once_printing(&token, &script);
	assert_eq!(run.value.stop, Some(RunStop::Stopped));
	assert_eq!(token_survivor_list(&token), Vec::<i32>::new());
}

#[test]
fn dropped_run_leaves_no_process_out_of_the_group() {
	for script in [OWN_GROUP, OWN_SESSION, NESTED_SESSION] {
		let tmp = tempfile::tempdir().unwrap();
		let token = token(&tmp);
		assert!(dropped_once_printing(&token, script));
		assert_eq!(token_survivor_list(&token), Vec::<i32>::new(), "{script}");
	}
}

#[test]
fn run_ended_by_itself_leaves_its_daemon_alone() {
	let started = RefCell::new(Vec::new());
	let _run = real_session(async |session| {
		let line = |line: &ChildLine| started.borrow_mut().extend(pid_list(line));
		let hook = RunHook {
			line: &line,
			..RunHook::default()
		};
		let program = bash("set -m; sleep 100 >/dev/null 2>&1 & echo $!");
		session
			.run_hooked(label!("bash"), None, program, hook)
			.await
			.unwrap()
	});
	let daemon = started.take()[0];
	terminate_pid(u32::try_from(daemon).unwrap()).unwrap();
	assert_eq!(survivor_list(&[daemon]), Vec::<i32>::new());
}

fn assert_nothing_left_behind_the_launcher(script: &str) {
	let tmp = tempfile::tempdir().unwrap();
	let token = token(&tmp);
	let run = real_session(async |session| {
		let spawned = Notify::new();
		let notify = |_| spawned.notify_one();
		let bound = |stopped| RunBound {
			hook: RunHook {
				spawned: &notify,
				..RunHook::default()
			},
			stopped,
			..RunBound::default()
		};
		let program = bash(script).env(TOKEN_NAME, &token);
		let stopped = session
			.run_bounded(
				label!("stopped"),
				None,
				program.clone(),
				bound(Some(Box::pin(spawned.notified()))),
			)
			.await
			.unwrap();
		let dropped = tokio::select! {
			_run = session.run_bounded(label!("dropped"), None, program, bound(None)) => false,
			() = spawned.notified() => true,
		};
		(stopped.stop, dropped)
	});
	assert_eq!(run.value, (Some(RunStop::Stopped), true));
	assert_eq!(token_survivor_list(&token), Vec::<i32>::new());
}

#[test]
#[ignore = "child of stop_before_setsid_leaves_nothing, which puts a slow setsid on its PATH"]
fn stop_and_drop_before_the_session_exists() {
	let Some(marker) = inner_marker() else {
		return;
	};
	assert_nothing_left_behind_the_launcher(&format!(
		"touch '{path}'; exec sleep 100",
		path = marker.display()
	));
	assert!(!marker.exists());
}

#[test]
fn stop_before_setsid_leaves_nothing() {
	passes_behind(&LauncherStyle::Slow, EARLY_TEST);
}

#[test]
#[ignore = "child of forked_launcher_leaves_nothing, which puts a forking setsid on its PATH"]
fn stop_and_drop_behind_a_forking_launcher() {
	if inner_marker().is_none() {
		return;
	}
	for script in ["echo up; exec sleep 100", OWN_GROUP, OWN_SESSION] {
		let tmp = tempfile::tempdir().unwrap();
		let token = token(&tmp);
		let run = stopped_once_printing(&token, script);
		assert_eq!(run.value.stop, Some(RunStop::Stopped));
		assert!(dropped_once_printing(&token, script));
		assert_eq!(token_survivor_list(&token), Vec::<i32>::new(), "{script}");
	}
}

#[test]
#[ignore = "child of missing_launcher_kills_the_group_alone, which has no setsid on its PATH"]
fn stop_and_drop_without_a_launcher() {
	if inner_marker().is_none() {
		return;
	}
	let tmp = tempfile::tempdir().unwrap();
	let token = token(&tmp);
	let in_group = "echo up; sleep 100 & wait";
	let run = stopped_once_printing(&token, in_group);
	assert_eq!(run.value.stop, Some(RunStop::Stopped));
	assert!(dropped_once_printing(&token, in_group));
	assert_eq!(token_survivor_list(&token), Vec::<i32>::new());
	let _run = stopped_once_printing(&token, "set -m; sleep 100 >/dev/null 2>&1 & echo up; wait");
	let daemon_list = token_survivor_list(&token);
	assert_eq!(daemon_list.len(), 1);
	terminate_pid(u32::try_from(daemon_list[0]).unwrap()).unwrap();
	assert_eq!(survivor_list(&daemon_list), Vec::<i32>::new());
}

#[test]
fn missing_launcher_kills_the_group_alone() {
	passes_behind(&LauncherStyle::Missing, MISSING_TEST);
}

#[test]
fn forked_launcher_leaves_nothing() {
	passes_behind(&LauncherStyle::Forking, FORKING_TEST);
}
