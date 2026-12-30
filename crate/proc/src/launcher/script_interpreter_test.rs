use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use super::script_interpreter::missing_interpreter;

fn missing_in(content: &[u8]) -> Option<PathBuf> {
	let tmp = tempfile::tempdir().unwrap();
	let script = tmp.path().join("tool");
	fs::write(&script, content).unwrap();
	missing_interpreter(&script)
}

#[test]
fn interpreter_that_is_not_there_is_named() {
	for content in [
		"#!/lost/interpreter",
		"#!/lost/interpreter\necho ran\n",
		"#! \t/lost/interpreter -x /other\n",
	] {
		assert_eq!(
			missing_in(content.as_bytes()),
			Some(PathBuf::from("/lost/interpreter")),
			"{content}"
		);
	}
}

#[test]
fn interpreter_of_any_byte_is_named() {
	assert_eq!(
		missing_in(b"#!/lost/\xff\n"),
		Some(PathBuf::from(OsStr::from_bytes(b"/lost/\xff")))
	);
}

#[test]
fn nothing_is_missing_without_a_lost_interpreter() {
	assert_eq!(missing_in(b"#!/\n"), None);
	assert_eq!(missing_in(b"#!\n/lost\n"), None);
	assert_eq!(missing_in(b"\x7fELF"), None);
	assert_eq!(missing_in(b""), None);
	assert_eq!(missing_interpreter(Path::new("/lost/tool")), None);
}
