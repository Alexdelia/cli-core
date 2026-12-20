use jiff::Timestamp;
use std::cell::Cell;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::Path;
use ui::test_support::run_input::at;
use ui::{ChildLine, Event, Record, Stream, TaskId, TransformId, encode};

pub(crate) const PREFIX: &str = "seed";

pub(crate) fn leader_started() -> Timestamp {
	at(1000)
}

pub(crate) fn appended(dir: &Path, record_list: &[Record]) {
	let mut file = OpenOptions::new()
		.create(true)
		.append(true)
		.open(dir.join("events.jsonl"))
		.unwrap();
	for record in record_list {
		file.write_all(format!("{}\n", encode(record)).as_bytes())
			.unwrap();
	}
}

pub(crate) fn on_task(task: u32, millisecond: i64, event: Event) -> Record {
	Record {
		seq: 0,
		at: at(millisecond),
		task: Some(TaskId(task)),
		event,
	}
}

pub(crate) fn started(task: u32, millisecond: i64, name: &str) -> Record {
	on_task(task, millisecond, task_started(name))
}

pub(crate) fn task_started(name: &str) -> Event {
	Event::TaskStarted {
		label: ui::Label::parse(name).unwrap(),
		command: None,
		transform: vec![TransformId::Default],
		invocation: None,
	}
}

pub(crate) fn output(text: &str) -> Event {
	Event::TaskOutput {
		stream: Stream::Stdout,
		line: ChildLine::new(text),
	}
}

pub(crate) fn task_event_list(record_list: &[Record]) -> Vec<(u32, Event)> {
	record_list
		.iter()
		.filter_map(|record| record.task.map(|task| (task.0, record.event.clone())))
		.collect()
}

pub(crate) fn released_after(count: u32) -> impl Fn() -> bool {
	let call = Cell::new(0_u32);
	move || {
		call.set(call.get().saturating_add(1));
		call.get() > count
	}
}
