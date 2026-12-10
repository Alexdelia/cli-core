use crate::exit_code::{PASSED_EXIT, UNAVAILABLE_EXIT, USAGE_EXIT};
use crate::scratch::Scratch;

fn assert_no_run_dir(argument_list: &[&str], code: i32) {
	let scratch = Scratch::new();
	let _assert = scratch.demo().args(argument_list).assert().code(code);
	assert!(!scratch.app_root().exists(), "{argument_list:?}");
}

#[test]
fn shell_init_writes_no_run_dir() {
	assert_no_run_dir(
		&["shell", "init", "bash", "--complete-alias", "/x"],
		PASSED_EXIT,
	);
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
fn replay_and_report_write_no_run_dir() {
	assert_no_run_dir(&["replay", "latest"], UNAVAILABLE_EXIT);
	assert_no_run_dir(&["report", "2026"], UNAVAILABLE_EXIT);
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
