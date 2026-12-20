use super::{QUEUE_BYTE_LIMIT, log_thread};
use crate::test_support::child_chunk::partial_chunk;
use crate::test_support::closed::closed;
use crate::test_support::gate::Gate;
use crate::test_support::reserved::reserved;
use crate::test_support::run_input::{PLAIN, header, stdio};
use std::io;
use std::mem::discriminant;
use std::thread;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::private_root::private_root;
use ui::test_support::recorded::event_list;
use ui::test_support::run_input::{at, task_start};
use ui::{ChildLine, Event, EventLog, Stream, TaskOutcome, label, resource};

#[test]
fn partial_line_is_recorded_while_output_is_kept() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.output(
			at(2),
			id,
			partial_chunk(Stream::Stdout, "half"),
			reserved(&journal, 4),
		);
		let _: TaskOutcome =
			closed(log_thread.close(at(3), Duration::from_millis(3), false, false)).unwrap();
	});
	assert!(event_list(&run_dir).unwrap().contains(&Event::TaskPartial {
		line: ChildLine::new("half"),
		stream: Stream::Stdout,
	}));
}

#[test]
fn abandoned_output_drops_its_partial_line() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let gate = Gate::default();
	let mut stdio = stdio(Box::new(gate.clone()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		journal.info(at(1), None, vec![resource::label(label!("held"))]);
		gate.wait_entered();
		journal.output(
			at(2),
			id,
			partial_chunk(Stream::Stdout, "half"),
			reserved(&journal, 4),
		);
		let closing = log_thread.close(at(3), Duration::from_millis(3), false, false);
		assert!(closing.abandon_output());
		gate.open();
		let _: TaskOutcome = closed(closing).unwrap();
	});
	let partial = Event::TaskPartial {
		line: ChildLine::new("half"),
		stream: Stream::Stdout,
	};
	assert!(
		event_list(&run_dir)
			.unwrap()
			.iter()
			.all(|event| discriminant(event) != discriminant(&partial))
	);
}
