use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use crate::event_check::{is_summary, overrides_pager, pipe_environment_is_clean};
use crate::exit_code::PASSED_EXIT;
use crate::scratch::{Scratch, text};

const FAILED_EXIT: i32 = 3;
const MISSING_EXIT: i32 = 127;
const NOT_EXECUTABLE_EXIT: i32 = 126;
const CLEARED_EXIT: i32 = 1;
const FAILING_SCRIPT: &str = "echo out; echo err >&2; exit 3";
const READ_WRITE: u32 = 0o644;
const CLEARED_PROGRESS_SCRIPT: &str = r"echo start; printf 'Building 8/8\r\033[2K'; exit 1";

const CLOSED_STDOUT_SCENARIO: &str = r#"
demo=$1
fifo=$2
mkfifo "$fifo"
exec 3<>"$fifo"
exec 4>"$fifo"
exec 3<&-
"$demo" exec -- bash -c 'echo out' >&4 4>&-
echo "exit=$?"
"#;

fn non_executable(dir: &Path) -> PathBuf {
	let path = dir.join("tool");
	fs::write(&path, "echo never\n").unwrap();
	fs::set_permissions(&path, Permissions::from_mode(READ_WRITE)).unwrap();
	path
}

#[test]
fn exec_streams_and_keeps_child_code() {
	let scratch = Scratch::new();
	let assert = scratch
		.exec()
		.args(["--", "bash", "-c", FAILING_SCRIPT])
		.assert()
		.code(FAILED_EXIT);
	let output = assert.get_output();
	let stdout = text(&output.stdout);
	let line_list: Vec<&str> = stdout.lines().collect();
	assert!(line_list.contains(&"bash | out"), "{stdout}");
	assert!(line_list.contains(&"bash | err"), "{stdout}");
	assert!(
		line_list.iter().any(|line| line.starts_with("KO bash -c ")),
		"{stdout}"
	);
	assert_eq!(text(&output.stderr), "");
	assert!(scratch.event_list().last().is_some_and(is_summary));
}

#[test]
fn exec_missing_program_exits_127() {
	let scratch = Scratch::new();
	let program = "demo-missing-program";
	let assert = scratch
		.exec()
		.args(["--", program])
		.assert()
		.code(MISSING_EXIT);
	let stderr = text(&assert.get_output().stderr);
	assert_eq!(stderr.lines().count(), 1, "{stderr}");
	assert!(stderr.contains(program), "{stderr}");
}

#[test]
fn exec_non_executable_exits_126() {
	let scratch = Scratch::new();
	let tool = non_executable(scratch.path());
	let _assert = scratch
		.exec()
		.arg("--")
		.arg(&tool)
		.assert()
		.code(NOT_EXECUTABLE_EXIT);
}

#[test]
fn exec_into_closed_stdout_keeps_summary() {
	let scratch = Scratch::new();
	let assert = scratch
		.bash(CLOSED_STDOUT_SCENARIO)
		.arg(scratch.path().join("stdout.fifo"))
		.assert()
		.success();
	let output = assert.get_output();
	assert_eq!(text(&output.stdout), "exit=74\n");
	assert_eq!(text(&output.stderr), "");
	assert!(scratch.event_list().last().is_some_and(is_summary));
}

#[test]
fn exec_in_a_pipe_keeps_the_pipe() {
	let scratch = Scratch::new();
	let _assert = scratch
		.exec()
		.args(["--", "bash", "-c", "[ -t 1 ] && echo tty || echo pipe"])
		.assert()
		.code(PASSED_EXIT);
	assert_eq!(
		fs::read_to_string(scratch.latest_task_log("bash")).unwrap(),
		"pipe\n"
	);
	let event_list = scratch.event_list();
	assert!(event_list.iter().any(pipe_environment_is_clean));
	assert!(!event_list.iter().any(overrides_pager));
}

#[test]
fn exec_drops_a_progress_line_cleared_before_exit() {
	let scratch = Scratch::new();
	let assert = scratch
		.exec()
		.args(["--", "bash", "-c", CLEARED_PROGRESS_SCRIPT])
		.assert()
		.code(CLEARED_EXIT);
	assert_eq!(
		fs::read_to_string(scratch.latest_task_log("bash")).unwrap(),
		"start\n"
	);
	let stdout = text(&assert.get_output().stdout);
	let line_list: Vec<&str> = stdout.lines().map(str::trim_start).collect();
	assert!(line_list.contains(&"bash | start"), "{stdout}");
	assert!(
		!line_list.iter().any(|line| line.starts_with("Building")),
		"{stdout}"
	);
}

#[test]
fn exec_passes_every_argument_after_the_double_dash_to_the_child() {
	let scratch = Scratch::new();
	let assert = scratch
		.exec()
		.args([
			"--",
			"bash",
			"-c",
			"echo \"$@\"; exit 1",
			"bash",
			"--markup",
			"--help",
			"--color=always",
			"--pty",
		])
		.assert()
		.code(CLEARED_EXIT);
	let output = assert.get_output();
	let stdout = text(&output.stdout);
	let line_list: Vec<&str> = stdout.lines().collect();
	assert_eq!(
		line_list.get(1),
		Some(&"bash | --markup --help --color=always --pty"),
		"{stdout}"
	);
	assert!(!stdout.contains('{'), "{stdout}");
	assert!(!stdout.contains('\x1b'), "{stdout}");
	assert_eq!(text(&output.stderr), "");
}

#[test]
fn child_of_a_run_does_not_inherit_its_lock() {
	let scratch = Scratch::new();
	let _assert = scratch
		.exec()
		.args(["--label", "fd", "--", "bash", "-c"])
		.arg("for fd in /proc/$$/fd/*; do readlink \"$fd\"; done; true")
		.assert()
		.success();
	let target_list = fs::read_to_string(scratch.latest_task_log("fd")).unwrap();
	assert!(target_list.contains("/dev/null"), "{target_list}");
	assert!(!target_list.contains("run.lock"), "{target_list}");
	assert!(!target_list.contains("events.jsonl"), "{target_list}");
}
