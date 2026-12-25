use std::cell::RefCell;

use proc::RunHook;
use tokio::sync::Notify;
use ui::{ChildLine, Event, TaskOutcome, label};

use crate::process_exit::{pid_list, survivor_list};
use crate::real_session::{bash, real_session};

#[test]
fn dropping_a_run_leaves_no_process_of_its_group() {
	let run = real_session(async |session| {
		let ready = Notify::new();
		let started = RefCell::new(Vec::new());
		let line = |line: &ChildLine| {
			started.borrow_mut().extend(pid_list(line));
			ready.notify_one();
		};
		let hook = RunHook {
			line: &line,
			..RunHook::default()
		};
		let program = bash("trap '' TERM; sleep 100 & echo \"$$ $!\"; wait");
		let dropped = tokio::select! {
			_finished = session.run_hooked(label!("bash"), None, program, hook) => false,
			() = ready.notified() => true,
		};
		(dropped, started.take())
	});
	let (dropped, pid_list) = run.value;
	assert!(dropped);
	assert_eq!(pid_list.len(), 2);
	assert_eq!(survivor_list(&pid_list), Vec::<i32>::new());
	assert!(run.record_list.iter().any(|record| matches!(
		record.event.clone(),
		Event::TaskFinished {
			duration_ms: _duration_ms,
			exit: None,
			outcome: TaskOutcome::Skipped,
		}
	)));
}
