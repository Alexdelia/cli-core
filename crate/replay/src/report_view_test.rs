#![cfg(feature = "report")]

use std::iter;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use app::Exit;
use app::test_support::sandbox::Sandbox;
use ui::test_support::captured_on::captured_on;
use ui::test_support::run_input::START;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{ReportOutcome, Stdio, Terminal};

use crate::test_support::notifying_writer::NotifyingWriter;
use crate::test_support::report_run::{finished_row, open_report_log, report_run};
use crate::test_support::shown::{run_with, shown};

struct Shown {
	diagnostic_count: usize,
	err: String,
	out: String,
}

fn view(word_list: &[&str]) -> Shown {
	let sandbox = Sandbox::new().unwrap();
	report_run(&sandbox);
	let (exit, captured) = shown(&sandbox, &[&["demo"], word_list].concat());
	assert_eq!(exit, Exit::Ok, "{word_list:?}");
	let err = captured.err.text().unwrap();
	Shown {
		diagnostic_count: err.matches("error: a.rs:").count(),
		err,
		out: captured.out.text().unwrap(),
	}
}

#[test]
fn report_of_a_report_run_shows_its_rows_and_every_count() {
	let report = view(&["report", "latest"]);
	assert_eq!(
		report.out,
		"CACHE clippy\nKO typos 5ms\nKO 0|1/1 CACHE 1 9ms\n"
	);
	assert_eq!(report.diagnostic_count, 32);
	assert!(
		report.err.contains("error: +8 more\n"),
		"{err}",
		err = report.err
	);
	assert!(!report.err.contains("old"), "{err}", err = report.err);
}

#[test]
fn report_with_all_shows_every_diagnostic_and_untouched_ones() {
	let report = view(&["report", "--all", "latest"]);
	assert_eq!(report.diagnostic_count, 40);
	assert!(!report.err.contains("more"), "{err}", err = report.err);
	assert!(
		report.err.contains("warning: b.rs:1: old\n"),
		"{err}",
		err = report.err
	);
	assert!(
		!report.out.contains("info: detail"),
		"{out}",
		out = report.out
	);
}

#[test]
fn report_with_verbose_shows_task_lines_and_infos() {
	let report = view(&["report", "--verbose", "latest"]);
	assert_eq!(
		report.out,
		"OK build 0ms\nCACHE clippy\nKO typos 5ms\ninfo: detail\nKO 0|1/1 CACHE 1 9ms\n"
	);
	assert_eq!(report.diagnostic_count, 32);
}

#[test]
fn replay_of_a_report_run_is_the_verbose_report() {
	let replay = view(&["replay", "latest"]);
	let report = view(&["report", "--verbose", "latest"]);
	assert_eq!(replay.out, report.out);
	assert_eq!(replay.err, report.err);
	let all = view(&["replay", "--all", "latest"]);
	assert_eq!(all.out, replay.out);
	assert_eq!(all.diagnostic_count, 40);
}

#[test]
fn report_of_a_live_report_run_follows_its_rows_to_the_end() {
	let sandbox = Sandbox::new().unwrap();
	let root = sandbox.log_root();
	let followed = SharedBuffer::default();
	let (written, write_seen) = mpsc::channel();
	let writer = NotifyingWriter::new(followed.clone(), written);
	let error = SharedBuffer::default();
	let mut stdio = Stdio::new(
		Box::new(writer),
		Box::new(error.clone()),
		Terminal::default(),
	);
	let watched = followed.clone();
	let (ready, opened) = mpsc::channel();
	let (exit, seen) = thread::scope(|scope| {
		let recording = scope.spawn(move || {
			let mut live = captured_on(Terminal::default());
			let mut log = open_report_log(&mut live.stdio, &root);
			finished_row(&mut log, 0, "typos", ReportOutcome::Passed, |_| {});
			ready.send(()).unwrap();
			let seen = iter::from_fn(|| write_seen.recv().ok())
				.any(|()| watched.text().unwrap().contains("OK typos"));
			finished_row(&mut log, 1, "clippy", ReportOutcome::Skipped, |_| {});
			let _outcome = log.finish(START, Duration::from_millis(9)).unwrap();
			seen
		});
		opened.recv().unwrap();
		let exit = run_with(sandbox.context(&mut stdio), &["demo", "report", "latest"]);
		(exit, recording.join().unwrap())
	});
	assert!(seen);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		followed.text().unwrap(),
		"OK typos 5ms\nSKIP clippy\nOK 1|0/1 SKIP 1 9ms\n"
	);
	assert_eq!(error.text().unwrap(), "");
}
