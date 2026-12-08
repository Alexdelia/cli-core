use crate::exit_code::{PASSED_EXIT, USAGE_EXIT};
use crate::scratch::Scratch;

fn assert_no_run_dir(argument_list: &[&str], code: i32) {
	let scratch = Scratch::new();
	let _assert = scratch.demo().args(argument_list).assert().code(code);
	assert!(!scratch.app_root().exists(), "{argument_list:?}");
}

#[test]
fn help_writes_no_run_dir() {
	assert_no_run_dir(&["--help"], PASSED_EXIT);
	assert_no_run_dir(&["exec", "--help"], PASSED_EXIT);
}

#[test]
fn version_writes_no_run_dir() {
	assert_no_run_dir(&["--version"], PASSED_EXIT);
}

#[test]
fn usage_error_writes_no_run_dir() {
	assert_no_run_dir(&["exec", "--nope"], USAGE_EXIT);
	assert_no_run_dir(&["bogus"], USAGE_EXIT);
}

#[test]
fn exec_writes_a_run_dir() {
	let scratch = Scratch::new();
	let _assert = scratch
		.exec()
		.args(["--", "echo", "hi"])
		.assert()
		.code(PASSED_EXIT);
	assert!(scratch.latest_event_file().is_file());
}
