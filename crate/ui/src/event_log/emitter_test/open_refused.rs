use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use clock::Clock as _;

use crate::event::{Stream, TaskId, TaskOutcome};
use crate::event_log::EventLog;
use crate::label;
use crate::run_dir::{DEFAULT_RETENTION, RunId};
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, line, task_end, unwritten_log};
use crate::test_support::failing_writer::failing_event_opener;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::task_start;

#[test]
fn run_goes_on_without_a_log_under_an_unwritable_root() {
	let tmp = tempfile::tempdir().unwrap();
	fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o500)).unwrap();
	let app = tmp.path().join("demo-1");
	let root = app.join("log");
	let mut captured = captured(None);
	let clock = clock();
	let result = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	);
	fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o700)).unwrap();
	let mut log = result.unwrap();
	assert!(log.is_broken());
	log.task(clock.now(), TaskId(0), task_start(label!("build")))
		.unwrap();
	log.output(clock.now(), TaskId(0), Stream::Stdout, line("x"))
		.unwrap();
	log.flush().unwrap();
	assert_eq!(log.log_path(TaskId(0)), None);
	assert!(!log.run_dir().exists());
	assert!(fs::create_dir_all(log.run_dir()).is_err());
	let end = task_end(TaskOutcome::Passed, Duration::ZERO);
	log.finish_task(clock.now(), TaskId(0), end).unwrap();
	assert_eq!(
		log.finish(clock.now(), clock.elapsed()).unwrap(),
		TaskOutcome::Passed
	);
	assert_eq!(
		captured.err.text().unwrap(),
		format!(
			"warning: cannot create run log in {app}: Permission denied (os error 13), the run goes on without it\n",
			app = app.display()
		)
	);
}

#[test]
fn refused_event_file_leaves_no_run_dir_and_is_told() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let result = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&|_: &Path| -> io::Result<Box<dyn Write + Send>> {
			Err(io::Error::from(io::ErrorKind::PermissionDenied))
		},
	);
	drop(result.unwrap());
	let message = captured.err.text().unwrap();
	assert!(
		message.starts_with(&format!(
			"warning: cannot create run log in {root}/",
			root = root.display()
		)),
		"{message}"
	);
	assert!(
		message.ends_with(": permission denied, the run goes on without it\n"),
		"{message}"
	);
	assert_eq!(run_dir_name_list(&root), Vec::<String>::new());
}

#[test]
fn latest_that_cannot_be_pointed_leaves_no_run_dir_and_is_told() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let foreign_latest = root.join("latest");
	fs::create_dir_all(&foreign_latest).unwrap();
	fs::write(foreign_latest.join("occupant"), "").unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let result = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	);
	drop(result.unwrap());
	let message = captured.err.text().unwrap();
	assert!(
		message.starts_with(&format!(
			"warning: cannot create run log in {root}: ",
			root = root.display()
		)),
		"{message}"
	);
	assert_eq!(run_dir_name_list(&root), Vec::<String>::new());
	assert!(foreign_latest.join("occupant").is_file());
}

#[test]
fn log_lost_with_its_first_line_is_told_at_once() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let result = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&failing_event_opener(0),
	);
	let log = result.unwrap();
	assert!(log.is_broken());
	let warning = format!("warning: {loss}\n", loss = unwritten_log(log.run_dir()));
	drop(log);
	assert_eq!(captured.err.text().unwrap(), warning);
}

fn run_dir_name_list(root: &Path) -> Vec<String> {
	fs::read_dir(root)
		.unwrap()
		.map(|entry| entry.unwrap().file_name().into_string().unwrap())
		.filter(|name| name.parse::<RunId>().is_ok())
		.collect()
}
