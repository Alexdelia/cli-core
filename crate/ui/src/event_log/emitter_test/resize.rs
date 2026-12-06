use std::fs;
use std::io;
use std::iter;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use clock::Clock as _;

use crate::console::{Stdio, Terminal};
use crate::event::{Event, Stream, TaskId, TaskOutcome, TerminalSize};
use crate::event_log::EventLog;
use crate::label;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{SIZE_POLL_INTERVAL, clock, header, line, task_end};
use crate::test_support::event_name::event_name_list;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::event_list;
use crate::test_support::run_input::task_start;
use crate::test_support::size_handle::SizeHandle;

#[test]
fn resize_emitted_once_on_change() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((24, 80)));
	let size = captured.size.clone();
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.info(clock.now(), None, Vec::new()).unwrap();
	size.set(Some(TerminalSize {
		cols: 100,
		rows: 30,
	}));
	clock.advance(SIZE_POLL_INTERVAL);
	log.info(clock.now(), None, Vec::new()).unwrap();
	clock.advance(SIZE_POLL_INTERVAL);
	log.info(clock.now(), None, Vec::new()).unwrap();
	size.set(None);
	clock.advance(SIZE_POLL_INTERVAL);
	log.info(clock.now(), None, Vec::new()).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let name_list = event_name_list(&run_dir);
	assert_eq!(
		name_list.iter().filter(|name| *name == "resized").count(),
		1
	);
	assert_eq!(
		event_list(&run_dir).unwrap()[2],
		Event::Resized(TerminalSize {
			cols: 100,
			rows: 30
		})
	);
}

#[test]
fn resize_listener_gets_each_recorded_size() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((24, 80)));
	let size = captured.size.clone();
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let heard_list = Arc::new(Mutex::new(Vec::new()));
	let listener_heard_list = Arc::clone(&heard_list);
	log.on_resize(Box::new(move |resized| {
		listener_heard_list.lock().unwrap().push(resized);
	}));
	let resized = TerminalSize {
		cols: 100,
		rows: 30,
	};
	size.set(Some(resized));
	clock.advance(SIZE_POLL_INTERVAL);
	log.info(clock.now(), None, Vec::new()).unwrap();
	assert_eq!(*heard_list.lock().unwrap(), [resized]);
	clock.advance(SIZE_POLL_INTERVAL);
	log.info(clock.now(), None, Vec::new()).unwrap();
	assert_eq!(*heard_list.lock().unwrap(), [resized]);
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
}

#[test]
fn size_polled_at_most_once_per_fifty_ms_of_record_time() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let size = SizeHandle::new(Some(TerminalSize { cols: 80, rows: 24 }));
	let poll_count = Arc::new(AtomicUsize::new(0));
	let mut stdio = Stdio::new(
		Box::new(io::sink()),
		Box::new(io::sink()),
		Terminal {
			is_terminal: true,
			size: size.get(),
			stderr_is_terminal: true,
		},
	)
	.with_size_poll({
		let polled_size = size.clone();
		let counted = Arc::clone(&poll_count);
		move || {
			let _previous = counted.fetch_add(1, Ordering::Relaxed);
			polled_size.get()
		}
	});
	let clock = clock();
	let mut log = EventLog::open(
		&mut stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	assert_eq!(poll_count.load(Ordering::Relaxed), 1);
	size.set(Some(TerminalSize {
		cols: 100,
		rows: 30,
	}));
	clock.advance(Duration::from_millis(49));
	log.info(clock.now(), None, Vec::new()).unwrap();
	assert_eq!(poll_count.load(Ordering::Relaxed), 1);
	clock.advance(Duration::from_millis(1));
	log.info(clock.now(), None, Vec::new()).unwrap();
	log.info(clock.now(), None, Vec::new()).unwrap();
	assert_eq!(poll_count.load(Ordering::Relaxed), 2);
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert_eq!(
		event_name_list(&run_dir)[..5],
		["run_started", "info", "resized", "info", "info"]
	);
}

#[test]
fn append_on_a_terminal_keeps_no_window() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((4, 80)));
	let size = captured.size.clone();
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
	for index in 1_u32..=6 {
		clock.advance(SIZE_POLL_INTERVAL);
		size.set(Some(TerminalSize { cols: 80, rows: 3 }));
		log.output(
			clock.now(),
			build,
			Stream::Stdout,
			line(&format!("line {index}")),
		)
		.unwrap();
	}
	log.finish_task(
		clock.now(),
		build,
		task_end(TaskOutcome::Failed, Duration::ZERO),
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let tail: String = iter::once("build $\n".to_owned())
		.chain((1_u32..=6).map(|index| format!("build | line {index}\n")))
		.collect();
	let out = captured.out.text().unwrap();
	assert!(out.starts_with(&tail), "{out}");
	let run_log = fs::read_to_string(run_dir.join("run.log")).unwrap();
	assert!(run_log.starts_with(&tail), "{run_log}");
	assert!(!event_name_list(&run_dir).contains(&"resized".to_owned()));
	assert_eq!(
		event_list(&run_dir).unwrap()[0],
		Event::RunStarted(header().into_header(None))
	);
}
