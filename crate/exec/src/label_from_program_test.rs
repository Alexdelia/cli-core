use std::ffi::OsStr;

use ui::label;

use crate::label_from_program::label_from_program;

#[test]
fn label_follows_the_program_file_name() {
	let case_list = [
		("/usr/bin/Git", label!("git")),
		("./my tool", label!("my-tool")),
		("__", label!("exec")),
		("cargo-nextest", label!("cargo-nextest")),
		("-x.sh", label!("x.sh")),
		("/", label!("exec")),
		("/opt/Tool\u{e9}", label!("tool-")),
	];
	for (program, expected) in case_list {
		assert_eq!(
			label_from_program(OsStr::new(program)),
			expected,
			"{program}"
		);
	}
}
