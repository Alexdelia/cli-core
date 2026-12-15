use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use clock::Clock as _;
use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::event::{Event, RunHeader, SCHEMA, TerminalSize};
use crate::event_log::EventLog;
use crate::event_log::event_opener::create_event_file;
use crate::event_log::run_opening::RunOpening;
use crate::label;
use crate::run_dir::{DEFAULT_RETENTION, RunId};
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{STORAGE_FULL, clock, header};
use crate::test_support::event_name::event_name_list;
use crate::test_support::failing_writer::failing_event_opener;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::event_list;
use crate::test_support::run_input::START_SECOND;
use crate::test_support::zone::zoned;

#[test]
fn open_records_header_and_points_latest() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((24, 80)));
	let clock = clock();
	let log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	let name = run_dir.file_name().unwrap().to_str().unwrap();
	let id: RunId = name.parse().unwrap();
	assert_eq!(id.timestamp().as_second(), START_SECOND);
	assert!(name.ends_with("_doctor_4242"));
	assert_eq!(fs::read_link(root.join("latest")).unwrap(), run_dir);
	assert_eq!(
		event_list(&run_dir).unwrap()[0],
		Event::RunStarted(RunHeader {
			argv: vec!["demo".to_owned(), "doctor".to_owned()],
			cwd: "/home".to_owned(),
			pid: 4242,
			process: label!("doctor"),
			#[cfg(feature = "report")]
			report_mode: false,
			schema: SCHEMA,
			scope: None,
			size: Some(TerminalSize { cols: 80, rows: 24 }),
			version: "0.1.0".to_owned(),
		})
	);
}

#[test]
fn open_names_the_run_dir_in_the_given_zone() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let opening = RunOpening::new(zoned(0), DEFAULT_RETENTION, &create_event_file);
	let log = EventLog::open_as(&mut captured.stdio, &root, header(), PLAIN, opening).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert_eq!(
		run_dir.file_name().unwrap(),
		"2026-10-23T15:30:00+02:00_doctor_4242"
	);
}

#[test]
fn open_unwritable_root_is_create_error() {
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
	let error = result.err().unwrap();
	let message = error.to_string();
	assert!(
		message.starts_with(&format!("cannot create run log in {}: ", app.display())),
		"{message}"
	);
}

#[test]
fn event_file_refused_is_create_error() {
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
	let message = result.err().unwrap().to_string();
	assert!(
		message.starts_with(&format!("cannot create run log in {}/", root.display())),
		"{message}"
	);
	assert!(message.ends_with(": permission denied"), "{message}");
	assert_eq!(run_dir_name_list(&root), Vec::<String>::new());
}

#[test]
fn latest_refused_is_create_error() {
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
	let message = result.err().unwrap().to_string();
	assert!(
		message.starts_with(&format!("cannot create run log in {}: ", root.display())),
		"{message}"
	);
	assert_eq!(run_dir_name_list(&root), Vec::<String>::new());
	assert!(foreign_latest.join("occupant").is_file());
}

#[test]
fn run_started_append_failure_is_append_error() {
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
	assert_eq!(result.err().unwrap().to_string(), STORAGE_FULL);
}

fn run_dir_name_list(root: &Path) -> Vec<String> {
	fs::read_dir(root)
		.unwrap()
		.map(|entry| entry.unwrap().file_name().into_string().unwrap())
		.filter(|name| name.parse::<RunId>().is_ok())
		.collect()
}

fn stuck_expired_run(root: &Path) -> PathBuf {
	let expired = Timestamp::from_second(START_SECOND.saturating_sub(30 * 86_400))
		.unwrap()
		.to_zoned_datetime(TimeZone::UTC);
	let stuck = root
		.join(RunId::new(expired, label!("doctor"), 1).to_string())
		.join("sub");
	fs::create_dir_all(&stuck).unwrap();
	fs::write(stuck.join("file"), "").unwrap();
	fs::set_permissions(&stuck, fs::Permissions::from_mode(0o500)).unwrap();
	stuck
}

#[test]
fn sweep_failure_is_a_warning() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let stuck = stuck_expired_run(&root);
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
	drop(log);
	fs::set_permissions(&stuck, fs::Permissions::from_mode(0o700)).unwrap();
	assert_eq!(event_name_list(&run_dir)[..2], ["run_started", "warn"]);
	assert_eq!(
		captured.err.text().unwrap(),
		format!(
			"warning: cannot remove expired runs under {}\n",
			root.display()
		)
	);
}

#[test]
fn live_without_a_terminal_size_records_the_default_size() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	let header = format!("{:?}", event_list(&run_dir).unwrap()[0]);
	assert!(
		header.contains("size: Some(TerminalSize { cols: 80, rows: 24 })"),
		"{header}"
	);
}

#[test]
fn open_live_log_keeps_the_terminal_size() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(Some((24, 80)));
	let clock = clock();
	let log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	assert_eq!(log.size(), Some(TerminalSize { cols: 80, rows: 24 }));
	let debug = format!("{log:?}");
	assert_eq!(
		debug,
		format!("EventLog {{ run_dir: {:?}, .. }}", log.run_dir())
	);
}
