use std::io;
use std::iter;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use app::test_support::sandbox::Sandbox;
use app::{Context, Exit};
use proc::Interrupt;
use proc::test_support::refused_interrupt::RefusedInterrupt;
use ui::test_support::captured_on::captured_on;
use ui::test_support::run_input::START;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{Stdio, Terminal};

use crate::test_support::notifying_writer::NotifyingWriter;
use crate::test_support::open_run::{open_log, passed_task};
use crate::test_support::output_interrupt::OutputInterrupt;
use crate::test_support::shown::{run_with, shown};

const BACKLOG_TASK_COUNT: u32 = 2000;

fn interrupted_after_a_second() -> Sandbox {
	Sandbox::new()
		.unwrap()
		.interrupted(vec![(Duration::from_secs(1), Interrupt::Interrupt)])
}

#[test]
fn report_of_a_live_run_follows_it_to_the_end() {
	let sandbox = Sandbox::new().unwrap();
	let root = sandbox.log_root();
	let followed = SharedBuffer::default();
	let (written, write_seen) = mpsc::channel();
	let writer = NotifyingWriter::new(followed.clone(), written);
	let mut stdio = Stdio::new(Box::new(writer), Box::new(io::sink()), Terminal::default());
	let watched = followed.clone();
	let (ready, opened) = mpsc::channel();
	let (exit, (seen, live)) = thread::scope(|scope| {
		let recording = scope.spawn(move || {
			let mut live = captured_on(Terminal::default());
			let mut log = open_log(&mut live.stdio, &root);
			passed_task(&mut log, 0, "build");
			ready.send(()).unwrap();
			let seen = iter::from_fn(|| write_seen.recv().ok())
				.any(|()| watched.text().unwrap().contains("OK build"));
			passed_task(&mut log, 1, "lint");
			let _outcome = log.finish(START, Duration::ZERO).unwrap();
			(seen, live.out.text().unwrap())
		});
		opened.recv().unwrap();
		let exit = run_with(sandbox.context(&mut stdio), &["demo", "report", "build"]);
		(exit, recording.join().unwrap())
	});
	assert!(seen);
	assert_eq!(exit, Exit::Ok);
	let text = followed.text().unwrap();
	assert_eq!(text, live);
	assert!(text.contains("OK lint"), "{text}");
	let (_, finished) = shown(&sandbox, &["demo", "report", "latest"]);
	assert_eq!(finished.out.text().unwrap(), text);
}

#[test]
fn interrupt_while_following_exits_130_with_what_was_shown() {
	let sandbox = interrupted_after_a_second();
	let mut live = captured_on(Terminal::default());
	let mut log = open_log(&mut live.stdio, &sandbox.log_root());
	passed_task(&mut log, 0, "build");
	let (exit, report) = shown(&sandbox, &["demo", "report", "latest"]);
	assert_eq!(exit, Exit::Code(130));
	assert_eq!(report.out.text().unwrap(), "OK build 0ms\n");
	assert_eq!(report.err.text().unwrap(), "");
	drop(log);
}

#[test]
fn interrupt_is_honoured_before_a_backlog_is_drained() {
	let sandbox = Sandbox::new().unwrap();
	let mut live = captured_on(Terminal::default());
	let mut log = open_log(&mut live.stdio, &sandbox.log_root());
	for id in 0..BACKLOG_TASK_COUNT {
		passed_task(&mut log, id, "build");
	}
	let mut report = captured_on(Terminal::default());
	let interrupt = OutputInterrupt::new(report.out.clone());
	let context = Context {
		signal_source: &interrupt,
		..sandbox.context(&mut report.stdio)
	};
	let exit = run_with(context, &["demo", "report", "latest"]);
	assert_eq!(exit, Exit::Code(130));
	let shown_count = report.out.text().unwrap().lines().count();
	assert!(
		shown_count < usize::try_from(BACKLOG_TASK_COUNT).unwrap(),
		"{shown_count}"
	);
	drop(log);
}

#[test]
fn replay_of_a_live_run_shows_it_without_waiting() {
	let sandbox = interrupted_after_a_second();
	let mut live = captured_on(Terminal::default());
	let mut log = open_log(&mut live.stdio, &sandbox.log_root());
	passed_task(&mut log, 0, "build");
	let (exit, replay) = shown(&sandbox, &["demo", "replay", "latest"]);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(replay.out.text().unwrap(), "OK build 0ms\n");
	drop(log);
}

fn follow_failure(
	sandbox: &Sandbox,
	context: impl FnOnce(Context<'_>) -> Context<'_>,
) -> (Exit, String) {
	let mut live = captured_on(Terminal::default());
	let log = open_log(&mut live.stdio, &sandbox.log_root());
	let mut report = captured_on(Terminal::default());
	let exit = run_with(
		context(sandbox.context(&mut report.stdio)),
		&["demo", "report", "latest"],
	);
	drop(log);
	(exit, report.err.text().unwrap())
}

#[test]
fn follow_without_a_runtime_is_os_error() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, err) = follow_failure(&sandbox, |context| Context {
		runtime: || Err(io::Error::from(io::ErrorKind::OutOfMemory)),
		..context
	});
	assert_eq!(exit, Exit::OsError);
	assert!(err.starts_with("error: cannot start the runtime"), "{err}");
}

#[test]
fn follow_without_signal_source_is_os_error() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, err) = follow_failure(&sandbox, |context| Context {
		signal_source: &RefusedInterrupt,
		..context
	});
	assert_eq!(exit, Exit::OsError);
	assert!(err.starts_with("error: cannot listen for signals"), "{err}");
}
