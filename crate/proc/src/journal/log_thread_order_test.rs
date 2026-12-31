use super::{QUEUE_BYTE_LIMIT, log_thread};
use crate::test_support::child_chunk::child_chunk;
use crate::test_support::closed::closed;
use crate::test_support::journal_feed::passed;
use crate::test_support::reserved::reserved;
use crate::test_support::run_input::{PLAIN, header, stdio};
use std::io;
use std::mem::discriminant;
use std::thread;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::private_root::private_root;
use ui::test_support::recorded::{event_list, recorded};
use ui::test_support::run_input::{at, task_start};
use ui::{
	ChildExit, ChildLine, Event, EventLog, Level, Stream, TaskId, TaskOutcome, TransformId, label,
	prose, resource,
};

fn ordered_event_list() -> Vec<Event> {
	let output = |text: &str| Event::TaskOutput {
		stream: Stream::Stdout,
		line: ChildLine::new(text),
	};
	vec![
		Event::TaskStarted {
			label: label!("build"),
			command: None,
			transform: vec![TransformId::Default],
			invocation: None,
		},
		output("1"),
		output("2"),
		output("3"),
		Event::Tick,
		Event::Info(vec![resource::label(label!("cache"))]),
		Event::Warn(prose!("slow").into()),
		Event::Error(prose!("flaky").into()),
		Event::Debug {
			level: Level::Debug,
			target: "proc".to_owned(),
			message: "spawned".to_owned(),
		},
		Event::TaskFinished {
			outcome: TaskOutcome::Passed,
			duration_ms: 7,
			exit: Some(ChildExit::Code(0)),
		},
		Event::Summary {
			cached: None,
			failed: None,
			outcome: TaskOutcome::Passed,
			passed: 1,
			skipped: None,
			total: 1,
			duration_ms: 9,
			waiting: 0,
		},
	]
}

#[test]
fn journal_keeps_order_across_clones() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let outcome = thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let other = journal.clone();
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		other.output(
			at(2),
			id,
			child_chunk(Stream::Stdout, &["1", "2"]),
			reserved(&other, 2),
		);
		journal.output(
			at(3),
			id,
			child_chunk(Stream::Stdout, &["3"]),
			reserved(&journal, 1),
		);
		other.tick(at(4), id);
		journal.info(at(5), Some(id), vec![resource::label(label!("cache"))]);
		other.warn(at(6), None, prose!("slow"));
		journal.error(at(7), Some(id), prose!("flaky"));
		other.debug(at(7), Level::Debug, "proc".to_owned(), "spawned".to_owned());
		journal.finish_task(at(8), id, passed(7));
		closed(log_thread.close(at(9), Duration::from_millis(9), false, false))
	});
	assert_eq!(outcome.unwrap(), TaskOutcome::Passed);
	assert_eq!(event_list(&run_dir).unwrap()[1..], ordered_event_list()[..]);
}

#[test]
fn journal_ids_are_sequential_across_clones() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let id_list = thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let other = journal.clone();
		let id_list = [
			journal.start(at(1), task_start(label!("a"))).unwrap(),
			other.start(at(2), task_start(label!("b"))).unwrap(),
			journal.start(at(3), task_start(label!("c"))).unwrap(),
		];
		let _: TaskOutcome =
			closed(log_thread.close(at(4), Duration::from_millis(4), false, false)).unwrap();
		id_list
	});
	assert_eq!(id_list, [TaskId(0), TaskId(1), TaskId(2)]);
	let started = Event::TaskStarted {
		command: None,
		invocation: None,
		label: label!("build"),
		transform: Vec::new(),
	};
	let started_list: Vec<Option<TaskId>> = recorded(&run_dir)
		.unwrap()
		.into_iter()
		.filter(|record| discriminant(&record.event) == discriminant(&started))
		.map(|record| record.task)
		.collect();
	assert_eq!(
		started_list,
		[Some(TaskId(0)), Some(TaskId(1)), Some(TaskId(2))]
	);
}
