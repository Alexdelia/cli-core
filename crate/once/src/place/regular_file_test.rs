use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;

use rustix::fs::{CWD, Mode, mkfifoat};

use super::open_regular;
use crate::test_support::set_mode;

#[test]
fn only_a_regular_file_opens() {
	let dir = tempfile::tempdir().unwrap();
	let file = dir.path().join("file");
	fs::write(&file, "content").unwrap();
	let opened = open_regular(&file).unwrap().unwrap();
	assert_eq!(io::read_to_string(opened).unwrap(), "content");
	let link = dir.path().join("link");
	symlink(&file, &link).unwrap();
	let pipe = dir.path().join("pipe");
	mkfifoat(CWD, &pipe, Mode::from_raw_mode(0o600)).unwrap();
	let socket = dir.path().join("socket");
	let _listener = UnixListener::bind(&socket).unwrap();
	let missing = dir.path().join("missing");
	let under_file = file.join("under");
	for path in [dir.path(), &link, &pipe, &socket, &missing, &under_file] {
		let absent = open_regular(path).unwrap();
		assert!(absent.is_none(), "{path}", path = path.display());
	}
}

#[test]
fn unreadable_file_is_an_error() {
	let dir = tempfile::tempdir().unwrap();
	let file = dir.path().join("file");
	fs::write(&file, "content").unwrap();
	set_mode(&file, 0o000);
	let error = open_regular(&file).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}
