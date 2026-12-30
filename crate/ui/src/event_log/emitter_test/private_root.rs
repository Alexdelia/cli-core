use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;

use crate::event_log::EventLog;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::header;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::run_input::at;

fn private_dir(dir: &Path, mode: u32) {
	fs::create_dir_all(dir).unwrap();
	fs::set_permissions(dir, fs::Permissions::from_mode(mode)).unwrap();
}

fn warning_without_a_log(root: &Path) -> String {
	let mut captured = captured(None);
	let result = EventLog::open(
		&mut captured.stdio,
		root,
		header(),
		PLAIN,
		at(0),
		DEFAULT_RETENTION,
	);
	let log = result.unwrap();
	assert!(log.is_broken());
	drop(log);
	captured.err.text().unwrap()
}

fn refused(dir: &Path) -> String {
	format!(
		"warning: cannot create run log in {dir}: permission denied, the run goes on without it\n",
		dir = dir.display()
	)
}

#[test]
fn open_refuses_an_app_dir_open_to_any_other_user() {
	let tmp = tempfile::tempdir().unwrap();
	let app = tmp.path().join("demo-1");
	private_dir(&app, 0o755);
	assert_eq!(warning_without_a_log(&app.join("log")), refused(&app));
}

#[test]
fn open_refuses_a_log_dir_open_to_any_other_user() {
	let tmp = tempfile::tempdir().unwrap();
	let app = tmp.path().join("demo-1");
	private_dir(&app, 0o700);
	let root = app.join("log");
	private_dir(&root, 0o770);
	assert_eq!(warning_without_a_log(&root), refused(&root));
}

#[test]
fn open_refuses_a_symlinked_app_dir() {
	let tmp = tempfile::tempdir().unwrap();
	let planted = tmp.path().join("planted");
	private_dir(&planted, 0o700);
	let app = tmp.path().join("demo-1");
	symlink(&planted, &app).unwrap();
	assert_eq!(warning_without_a_log(&app.join("log")), refused(&app));
}

#[test]
fn open_accepts_private_dir_it_did_not_create() {
	let tmp = tempfile::tempdir().unwrap();
	let app = tmp.path().join("demo-1");
	private_dir(&app, 0o700);
	let mut captured = captured(None);
	let log = EventLog::open(
		&mut captured.stdio,
		&app.join("log"),
		header(),
		PLAIN,
		at(0),
		DEFAULT_RETENTION,
	);
	assert!(!log.unwrap().is_broken());
}
