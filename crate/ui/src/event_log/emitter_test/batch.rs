use std::time::Duration;

use clock::Clock as _;

use crate::console::{Stdio, Terminal};
use crate::event::{Stream, TaskId, TaskOutcome, decode};
use crate::event_log::EventLog;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::disk_probe::DiskProbe;
use crate::test_support::emit_input::{clock, header, line, task_end};
use crate::test_support::event_name::event_name;
use crate::test_support::failing_writer::recording_event_opener;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::task_start;
use crate::test_support::shared_buffer::SharedBuffer;
use crate::{label, prose};

const OUTPUT_COUNT: usize = 100;

#[test]
fn batch_is_one_write_per_flush() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let accepted = SharedBuffer::default();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&recording_event_opener(usize::MAX, accepted.clone()),
	)
	.unwrap();
	let opened_write_count = accepted.write_offset_list().len();
	for _ in 0..OUTPUT_COUNT {
		log.output(clock.now(), TaskId(0), Stream::Stdout, line("x"))
			.unwrap();
	}
	assert_eq!(accepted.write_offset_list().len(), opened_write_count);
	log.flush().unwrap();
	let write_offset_list = accepted.write_offset_list();
	assert_eq!(
		write_offset_list.len(),
		opened_write_count.saturating_add(1)
	);
	let text = accepted.text().unwrap();
	let batch = text.get(write_offset_list[opened_write_count]..).unwrap();
	assert_eq!(batch.lines().count(), OUTPUT_COUNT);
}

#[test]
fn failed_task_log_is_on_disk_before_its_tail() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	for text in ["one", "two", "three"] {
		log.output(clock.now(), build, Stream::Stdout, line(text))
			.unwrap();
	}
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Failed, Duration::ZERO),
	)
	.unwrap();
	let log_path = log.run_dir().join("build.log");
	log.flush().unwrap();
	let printed = captured.out.text().unwrap();
	assert!(
		printed.starts_with(&format!(
			"build $\nbuild | one\nbuild | two\nbuild | three\nbuild = {}\nKO build",
			log_path.display()
		)),
		"{printed}"
	);
}

#[test]
fn record_is_on_disk_before_its_console_text() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let probe = DiskProbe::watching(&root);
	let mut stdio = Stdio::new(
		Box::new(probe.clone()),
		Box::new(probe.clone()),
		Terminal::default(),
	);
	let clock = clock();
	let mut log = EventLog::open(
		&mut stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	log.output(clock.now(), build, Stream::Stdout, line("compiling"))
		.unwrap();
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Passed, Duration::ZERO),
	)
	.unwrap();
	assert_eq!(probe.sighting_list(), Vec::<(String, String)>::new());
	log.flush().unwrap();
	log.warn(clock.now(), None, prose!("careful")).unwrap();
	log.flush().unwrap();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let sighting_list: Vec<(String, String)> = probe
		.sighting_list()
		.into_iter()
		.map(|(written, last_record)| {
			let first_word = written.split_whitespace().next().unwrap().to_owned();
			(first_word, event_name(&decode(&last_record).unwrap().event))
		})
		.collect();
	let expected = [
		("OK", "task_finished"),
		("warning:", "warn"),
		("OK", "summary"),
	]
	.map(|(word, name)| (word.to_owned(), name.to_owned()));
	assert_eq!(sighting_list, expected);
}
