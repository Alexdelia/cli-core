use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use crate::scratch::{Scratch, text};

const ANSWER_EXIT: i32 = 113;
const NOT_RUN_EXIT: i32 = 126;
const MISSING_EXIT: i32 = 127;
const READ_WRITE: u32 = 0o644;
const READ_EXECUTE: u32 = 0o755;

fn tool(directory: &Path, content: &str, mode: u32) -> PathBuf {
	let path = directory.join("tool");
	fs::write(&path, content).unwrap();
	fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
	path
}

fn refusal(scratch: &Scratch, launch: &[&str], code: i32) -> String {
	let assert = scratch
		.demo()
		.arg("launch-child")
		.args(launch)
		.assert()
		.code(code)
		.stdout("");
	text(&assert.get_output().stderr)
}

fn assert_refused(launch: &[&str], code: i32, expected: &str) {
	let stderr = refusal(&Scratch::new(), launch, code);
	assert_eq!(stderr, format!("error: {expected}\n"));
}

#[test]
fn script_is_refused_by_the_name_of_its_missing_interpreter() {
	let scratch = Scratch::new();
	let tool = tool(scratch.path(), "#!/lost/interpreter\n", READ_EXECUTE);
	let assert = scratch
		.exec()
		.args(["--label", "tool", "--"])
		.arg(&tool)
		.assert()
		.code(MISSING_EXIT);
	let stdout = text(&assert.get_output().stdout);
	let expected = format!(
		"error: cannot run {tool}: its interpreter /lost/interpreter is missing\n",
		tool = tool.display()
	);
	assert!(stdout.contains(&format!("tool | {expected}")), "{stdout}");
	assert_eq!(
		fs::read_to_string(scratch.latest_task_log("tool")).unwrap(),
		expected
	);
}

#[test]
fn command_that_is_gone_is_refused_by_name() {
	assert_refused(
		&["--", "demo-no-such-program"],
		MISSING_EXIT,
		"cannot run demo-no-such-program: No such file or directory (os error 2)",
	);
}

#[test]
fn command_that_is_not_executable_is_refused_by_name() {
	let scratch = Scratch::new();
	let tool = tool(scratch.path(), "echo never\n", READ_WRITE);
	let name = tool.display().to_string();
	assert_refused(
		&["--", &name],
		NOT_RUN_EXIT,
		&format!("cannot run {name}: Permission denied (os error 13)"),
	);
}

#[test]
fn process_that_leads_a_session_cannot_launch() {
	let demo = env!("CARGO_BIN_EXE_demo");
	assert_refused(
		&["--", demo, "launch-child", "--", "bash", "-c", "echo never"],
		NOT_RUN_EXIT,
		"cannot start a session: Operation not permitted (os error 1)",
	);
}

#[test]
fn terminal_that_is_none_is_refused() {
	assert_refused(
		&["--ctty", "--", "bash", "-c", "echo never"],
		NOT_RUN_EXIT,
		"cannot take the terminal: Inappropriate ioctl for device (os error 25)",
	);
}

#[test]
fn launcher_asked_without_a_command_only_answers() {
	let scratch = Scratch::new();
	assert_eq!(refusal(&scratch, &[], ANSWER_EXIT), "");
	assert!(!scratch.app_root().exists());
}
