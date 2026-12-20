use crate::journal::{Journal, LogThread, log_thread};
use crate::test_support::gate::Gate;
use crate::test_support::run_input::{PLAIN, header, stdio};
use std::thread;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::private_root::private_root;
use ui::test_support::run_input::{at, task_start};
use ui::{ChildExit, EventLog, TaskEnd, TaskId, TaskOutcome, label, resource};

pub(crate) const OVERSIZED_LINE_LEN: usize = 1 << 20;

pub(crate) const BUDGET_LIMIT: usize = 10;

pub(crate) fn passed(millisecond: u64) -> TaskEnd {
	TaskEnd {
		outcome: TaskOutcome::Passed,
		duration: Duration::from_millis(millisecond),
		exit: Some(ChildExit::Code(0)),
	}
}

pub(crate) fn held_budget<T>(check: impl FnOnce(&Journal, LogThread, &Gate) -> T) -> T {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let gate = Gate::default();
	let mut stdio = stdio(Box::new(gate.clone()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, CancellationToken::new(), BUDGET_LIMIT);
		let _: TaskId = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.info(at(1), None, vec![resource::label(label!("held"))]);
		gate.wait_entered();
		check(&journal, log_thread, &gate)
	})
}
