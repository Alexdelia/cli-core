use std::fs;
use std::io::{self, Write};
use std::path::Path;

use clock::Clock as _;

use crate::event_log::EventLog;
use crate::run_dir::{DEFAULT_RETENTION, is_live};
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header};
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;

#[test]
fn open_log_is_live_until_finished() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	assert!(is_live(&run_dir).unwrap());
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	assert!(!is_live(&run_dir).unwrap());
}

#[test]
fn dropped_log_is_no_longer_live() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let log = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&|_: &Path| -> io::Result<Box<dyn Write + Send>> { Ok(Box::new(io::sink())) },
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	assert!(is_live(&run_dir).unwrap());
	drop(log);
	assert!(!is_live(&run_dir).unwrap());
}

#[test]
fn run_that_cannot_be_locked_leaves_no_run_dir_and_goes_on() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let opened = EventLog::open_with(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&|run_dir: &Path| -> io::Result<Box<dyn Write + Send>> {
			fs::create_dir_all(run_dir.join("run.lock"))
				.map(|()| -> Box<dyn Write + Send> { Box::new(io::sink()) })
		},
	);
	let log = opened.unwrap();
	assert!(log.is_broken());
	assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
	drop(log);
	let warning = captured.err.text().unwrap();
	assert!(
		warning.starts_with("warning: cannot create run log in "),
		"{warning}"
	);
}
