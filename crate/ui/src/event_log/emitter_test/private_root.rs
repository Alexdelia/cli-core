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

fn open_error(root: &Path) -> String {
	let mut captured = captured(None);
	let result = EventLog::open(
		&mut captured.stdio,
		root,
		header(),
		PLAIN,
		at(0),
		DEFAULT_RETENTION,
	);
	result.err().unwrap().to_string()
}

fn refused(dir: &Path) -> String {
	format!(
		"cannot create run log in {}: permission denied",
		dir.display()
	)
}

#[test]
fn open_refuses_an_app_dir_open_to_any_other_user() {
	let tmp = tempfile::tempdir().unwrap();
	let app = tmp.path().join("demo-1");
	private_dir(&app, 0o755);
	assert_eq!(open_error(&app.join("log")), refused(&app));
}

#[test]
fn open_refuses_a_log_dir_open_to_any_other_user() {
	let tmp = tempfile::tempdir().unwrap();
	let app = tmp.path().join("demo-1");
	private_dir(&app, 0o700);
	let root = app.join("log");
	private_dir(&root, 0o770);
	assert_eq!(open_error(&root), refused(&root));
}

#[test]
fn open_refuses_a_symlinked_app_dir() {
	let tmp = tempfile::tempdir().unwrap();
	let planted = tmp.path().join("planted");
	private_dir(&planted, 0o700);
	let app = tmp.path().join("demo-1");
	symlink(&planted, &app).unwrap();
	assert_eq!(open_error(&app.join("log")), refused(&app));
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
	let _opened = log.unwrap();
}
