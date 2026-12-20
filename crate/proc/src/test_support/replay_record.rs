use crate::program::Program;
use crate::redaction::Redaction;
use crate::replay::Replay;
use crate::runner::{Child, ChildEvent, LocalFuture, Runner as _, SpawnError};
use crate::test_support::event_file::event_file;
use crate::test_support::task_record::run_started;
use clock::{Clock, SystemClock};
use std::iter;
use std::time::Duration;
use ui::test_support::run_input::at;
use ui::{ChildExit, Record, SCHEMA};

pub(crate) fn clock() -> SystemClock {
	SystemClock::at(at(0))
}

pub(crate) fn program(argv: &[&str]) -> Program {
	Program::new(argv[0], "/").arg_list(&argv[1..])
}

pub(crate) fn replay_redacted(record_list: Vec<Record>, redaction: Redaction) -> Replay {
	let tmp = tempfile::tempdir().unwrap();
	let fixture: Vec<Record> = iter::once(run_started(SCHEMA)).chain(record_list).collect();
	Replay::from_event_file(&event_file(tmp.path(), &fixture), redaction).unwrap()
}

pub(crate) fn replay(record_list: Vec<Record>) -> Replay {
	replay_redacted(record_list, Redaction::new(None, None))
}

pub(crate) fn spawn_error(replay: &Replay, program: &Program) -> SpawnError {
	replay.spawn(program, None, &clock()).err().unwrap()
}

pub(crate) fn served<'child>(
	clock: &'child dyn Clock,
	child: &'child mut dyn Child,
) -> LocalFuture<'child, Vec<(Duration, ChildEvent)>> {
	Box::pin(async move {
		let mut event_list = Vec::new();
		while let Some(event) = child.next().await {
			event_list.push((clock.elapsed(), event));
		}
		event_list
	})
}

pub(crate) fn exit(code: i32) -> ChildEvent {
	ChildEvent::Exited(Some(ChildExit::Code(code)))
}
