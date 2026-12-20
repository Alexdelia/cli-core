use crate::test_support::event_kind::is_task_finished;
use crate::test_support::scripted_child::ScriptedChild;
use jiff::Timestamp;
use std::time::Duration;
use ui::{ChildExit, ChildLine, Event, Record, Stream};

pub(crate) const QUEUED_LINE: &str = "abcdef";

pub(crate) const QUEUED_CHUNK_COST: usize = QUEUED_LINE.len() + size_of::<ChildLine>();

pub(crate) const BUDGET_LIMIT: usize =
	QUEUED_CHUNK_COST.saturating_add(QUEUED_CHUNK_COST.div_euclid(2));

pub(crate) fn at_list(record_list: &[Record], wanted: impl Fn(&Event) -> bool) -> Vec<Timestamp> {
	record_list
		.iter()
		.filter(|record| wanted(&record.event))
		.map(|record| record.at)
		.collect()
}

pub(crate) fn finished_event(record_list: &[Record]) -> Event {
	record_list
		.iter()
		.map(|record| record.event.clone())
		.find(is_task_finished)
		.unwrap()
}

pub(crate) fn exiting_at(offset: Duration, code: i32) -> ScriptedChild {
	ScriptedChild::default().exit(offset, Some(ChildExit::Code(code)))
}

pub(crate) fn output(stream: Stream, text: &str) -> Event {
	Event::TaskOutput {
		stream,
		line: ChildLine::new(text),
	}
}

pub(crate) fn partial(stream: Stream, text: &str) -> Event {
	Event::TaskPartial {
		stream,
		line: ChildLine::new(text),
	}
}
