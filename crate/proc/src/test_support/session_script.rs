use std::time::Duration;

use jiff::Timestamp;
use ui::{ChildExit, Event, Record, Stream};

use crate::program::Program;
use crate::test_support::event_kind::is_task_finished;
use crate::test_support::millisecond::millisecond;
use crate::test_support::scripted_child::ScriptedChild;

pub(crate) fn second(count: u64) -> Duration {
	Duration::from_secs(count)
}

pub(crate) fn program(name: &str) -> Program {
	Program::new(name, "/")
}

pub(crate) fn long_running() -> ScriptedChild {
	ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["working"])
		.exit(second(60), Some(ChildExit::Code(0)))
}

pub(crate) fn finished_list(record_list: &[Record]) -> Vec<(Timestamp, Event)> {
	record_list
		.iter()
		.filter(|record| is_task_finished(&record.event))
		.map(|record| (record.at, record.event.clone()))
		.collect()
}
