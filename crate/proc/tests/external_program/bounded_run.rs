use std::cell::RefCell;
use std::fs;
use std::time::Duration;

use proc::{RunBound, RunHook, RunStop};
use rustix::fs::{CWD, FileType, Mode, mknodat};
use tokio::sync::Notify;
use ui::{ChildExit, ChildLine, Event, TaskOutcome, label};

use crate::process_exit::{pid_list, survivor_list};
use crate::real_session::{bash, finished_with, real_session, real_session_on_paused_time};

const LIMIT: Duration = Duration::from_secs(30);
const GRACE: Duration = Duration::from_secs(5);

#[test]
fn limit_kills_a_child_ignoring_terminate_and_its_grandchild() {
	let tmp = tempfile::tempdir().unwrap();
	let ready = tmp.path().join("ready");
	mknodat(CWD, &ready, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).unwrap();
	let run = real_session_on_paused_time(async |session| {
		let started = RefCell::new(String::new());
		let spawned = |_| {
			let _empty: String = started.replace(fs::read_to_string(&ready).unwrap());
		};
		let bound = RunBound {
			hook: RunHook {
				spawned: &spawned,
				..RunHook::default()
			},
			limit: Some(LIMIT),
			..RunBound::default()
		};
		let program = bash(&format!(
			"trap '' TERM; sleep 100 & echo \"$$ $!\" >'{path}'; wait",
			path = ready.display()
		));
		let bounded = session
			.run_bounded(label!("bash"), None, program, bound)
			.await
			.unwrap();
		(bounded, started.take())
	});
	let (bounded, started) = run.value;
	let pid_list = pid_list(&ChildLine::new(started));
	assert_eq!(pid_list.len(), 2);
	assert_eq!(survivor_list(&pid_list), Vec::<i32>::new());
	assert_eq!(bounded.stop, Some(RunStop::TimedOut));
	assert_eq!(bounded.finished.outcome, TaskOutcome::Failed);
	assert!(run.elapsed >= LIMIT.saturating_add(GRACE));
}

#[test]
fn stop_ends_the_group_and_the_run_is_not_failed() {
	let run = real_session(async |session| {
		let ready = Notify::new();
		let started = RefCell::new(Vec::new());
		let line = |line: &ChildLine| {
			started.borrow_mut().extend(pid_list(line));
			ready.notify_one();
		};
		let bound = RunBound {
			hook: RunHook {
				line: &line,
				..RunHook::default()
			},
			stopped: Some(Box::pin(ready.notified())),
			..RunBound::default()
		};
		let program = bash("sleep 100 & echo \"$$ $!\"; wait");
		let bounded = session
			.run_bounded(label!("bash"), None, program, bound)
			.await
			.unwrap();
		(bounded, started.take())
	});
	let (bounded, pid_list) = run.value;
	assert_eq!(pid_list.len(), 2);
	assert_eq!(survivor_list(&pid_list), Vec::<i32>::new());
	assert_eq!(bounded.stop, Some(RunStop::Stopped));
	assert_eq!(bounded.finished.outcome, TaskOutcome::Skipped);
	assert!(finished_with(
		&run.record_list,
		TaskOutcome::Skipped,
		ChildExit::Signal(15)
	));
	assert!(run.record_list.iter().any(|record| matches!(
		record.event.clone(),
		Event::Summary {
			cached: None,
			duration_ms: _duration_ms,
			failed: None,
			outcome: TaskOutcome::Passed,
			passed: 0,
			skipped: None,
			total: 1,
			waiting: 0,
		}
	)));
}
