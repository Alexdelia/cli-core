#![cfg(feature = "report")]

use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use clock::Clock as _;

use crate::console::{Stdio, Terminal};
use crate::event::{Event, Notice, TaskOutcome};
use crate::event_log::LogError;
use crate::label;
use crate::prose;
use crate::report::ReportOutcome;
use crate::resource;
use crate::test_support::captured::failing;
use crate::test_support::emit_input::clock;
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::event_list;
use crate::test_support::report_log::{open_report, waiting_row};

fn reported(mut stdio: Stdio) -> (tempfile::TempDir, PathBuf, Result<TaskOutcome, LogError>) {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let clock = clock();
	let mut log = open_report(&mut stdio, &root);
	let run_dir = log.run_dir().to_path_buf();
	let mut written = Ok(());
	for (index, name) in [label!("first"), label!("second")].into_iter().enumerate() {
		let id = waiting_row(&mut log, clock.now(), u32::try_from(index).unwrap(), name);
		let finished = log.report_finished(
			clock.now(),
			id,
			ReportOutcome::Failed,
			Duration::from_millis(4),
		);
		written = written.and(finished);
	}
	let ended = log.finish(clock.now(), clock.elapsed());
	(tmp, run_dir, written.and(ended))
}

#[test]
fn closed_stdout_stops_the_console_and_completes_the_run_log() {
	let (_tmp, run_dir, ended) = reported(failing(Some(5), None));
	assert_eq!(ended.unwrap(), TaskOutcome::Failed);
	let run_log = fs::read_to_string(run_dir.join("run.log")).unwrap();
	assert!(run_log.contains("KO first 4ms"), "{run_log:?}");
	assert!(run_log.contains("KO second 4ms"), "{run_log:?}");
	assert!(run_log.contains("KO 0|2/2"), "{run_log:?}");
	assert!(matches!(
		event_list(&run_dir).unwrap().last(),
		Some(Event::Summary {
			cached: _cached,
			duration_ms: _duration_ms,
			failed: Some(2),
			outcome: TaskOutcome::Failed,
			passed: 0,
			skipped: _skipped,
			total: 2,
			waiting: 0,
		})
	));
}

#[test]
fn closed_stderr_stops_the_console_too() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let clock = clock();
	let mut stdio = failing(None, Some(0));
	let mut log = open_report(&mut stdio, &root);
	log.warn(
		clock.now(),
		None,
		Notice::from(prose!("{}", resource::label(label!("careful")))),
	)
	.unwrap();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Passed
	);
}

#[test]
fn another_console_failure_still_fails_the_sink() {
	let stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(io::sink()),
		Terminal::default(),
	);
	let (_tmp, _run_dir, ended) = reported(stdio);
	let error = ended.unwrap_err();
	assert!(
		matches!(&error, LogError::Sink(source) if source.kind() == io::ErrorKind::StorageFull),
		"{error:?}"
	);
}
